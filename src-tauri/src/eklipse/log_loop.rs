//! OVERWATCH Log Loop Engine
//!
//! Continuous log polling and processing with:
//! - Multiple log sources (system, traffic, threat, crash, sysd)
//! - Ring buffer storage with configurable retention
//! - Real-time filtering and pattern matching
//! - WebSocket broadcast for log streaming

use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use tokio::sync::broadcast;

use super::websocket::{LogMessage, LogSeverity, LogSource};

// ═══════════════════════════════════════════════════════════════════════════════
// LOG ENTRY
// ═══════════════════════════════════════════════════════════════════════════════

/// A single log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub source: LogSource,
    pub severity: LogSeverity,
    pub module: Option<String>,
    pub message: String,
    pub raw_text: String,
    pub metadata: HashMap<String, String>,
    /// Flag for known patterns
    pub pattern_match: Option<String>,
}

impl LogEntry {
    pub fn new(source: LogSource, severity: LogSeverity, message: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            source,
            severity,
            module: None,
            message: message.to_string(),
            raw_text: message.to_string(),
            metadata: HashMap::new(),
            pattern_match: None,
        }
    }

    pub fn with_module(mut self, module: &str) -> Self {
        self.module = Some(module.to_string());
        self
    }

    pub fn with_metadata(mut self, key: &str, value: &str) -> Self {
        self.metadata.insert(key.to_string(), value.to_string());
        self
    }

    pub fn with_pattern(mut self, pattern: &str) -> Self {
        self.pattern_match = Some(pattern.to_string());
        self
    }

    /// Convert to WebSocket message
    pub fn to_ws_message(&self, device_id: &str) -> LogMessage {
        LogMessage {
            device_id: device_id.to_string(),
            source: self.source,
            severity: self.severity,
            timestamp: self.timestamp,
            message: self.message.clone(),
            metadata: if self.metadata.is_empty() {
                None
            } else {
                Some(self.metadata.clone())
            },
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG FILTER
// ═══════════════════════════════════════════════════════════════════════════════

/// Filter configuration for logs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogFilter {
    pub id: String,
    pub label: String,
    pub filter_type: LogFilterType,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
#[serde(rename_all = "snake_case")]
pub enum LogFilterType {
    /// Filter by severity levels
    Severity(Vec<LogSeverity>),
    /// Match keywords (OR logic)
    Keyword(Vec<String>),
    /// Custom regex pattern
    Regex(String),
    /// Filter by log source
    Source(Vec<LogSource>),
    /// Filter by zone name
    Zone(Vec<String>),
    /// Filter by time range
    TimeRange { start: DateTime<Utc>, end: DateTime<Utc> },
    /// Exclude keywords (noise suppression)
    Exclude(Vec<String>),
}

impl LogFilter {
    /// Check if a log entry matches this filter
    pub fn matches(&self, entry: &LogEntry) -> bool {
        if !self.enabled {
            return true;
        }

        match &self.filter_type {
            LogFilterType::Severity(severities) => severities.contains(&entry.severity),
            LogFilterType::Keyword(keywords) => {
                keywords.iter().any(|kw| entry.message.to_lowercase().contains(&kw.to_lowercase()))
            }
            LogFilterType::Regex(pattern) => {
                if let Ok(re) = Regex::new(pattern) {
                    re.is_match(&entry.message)
                } else {
                    false
                }
            }
            LogFilterType::Source(sources) => sources.contains(&entry.source),
            LogFilterType::Zone(zones) => {
                if let Some(zone) = entry.metadata.get("zone") {
                    zones.contains(zone)
                } else {
                    true // No zone info, don't filter out
                }
            }
            LogFilterType::TimeRange { start, end } => {
                entry.timestamp >= *start && entry.timestamp <= *end
            }
            LogFilterType::Exclude(keywords) => {
                !keywords.iter().any(|kw| entry.message.to_lowercase().contains(&kw.to_lowercase()))
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG PATTERN
// ═══════════════════════════════════════════════════════════════════════════════

/// Pattern for matching known issues in logs
#[derive(Debug, Clone)]
pub struct LogPattern {
    pub id: String,
    pub name: String,
    pub description: String,
    pub regex: Regex,
    pub severity_override: Option<LogSeverity>,
    pub category: PatternCategory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatternCategory {
    PbpRelated,
    HaRelated,
    ResourcePressure,
    SecurityEvent,
    SystemError,
    Configuration,
    Connectivity,
    Performance,
}

impl LogPattern {
    pub fn new(id: &str, name: &str, pattern: &str, category: PatternCategory) -> Option<Self> {
        Regex::new(pattern).ok().map(|regex| Self {
            id: id.to_string(),
            name: name.to_string(),
            description: String::new(),
            regex,
            severity_override: None,
            category,
        })
    }

    pub fn with_description(mut self, desc: &str) -> Self {
        self.description = desc.to_string();
        self
    }

    pub fn with_severity(mut self, severity: LogSeverity) -> Self {
        self.severity_override = Some(severity);
        self
    }

    /// Check if pattern matches
    pub fn matches(&self, text: &str) -> bool {
        self.regex.is_match(text)
    }
}

/// Built-in patterns for PAN-OS logs
pub fn builtin_log_patterns() -> Vec<LogPattern> {
    vec![
        LogPattern::new(
            "PAT-001",
            "PBP Activation",
            r"(?i)packet.?buffer.?protection|PBP.*(activated|triggered)",
            PatternCategory::PbpRelated,
        )
        .map(|p| p.with_severity(LogSeverity::Critical)),

        LogPattern::new(
            "PAT-002",
            "HA State Change",
            r"(?i)high.?availability.*(transition|failover|state.?change)|HA.*(active|passive|suspended)",
            PatternCategory::HaRelated,
        )
        .map(|p| p.with_severity(LogSeverity::Warning)),

        LogPattern::new(
            "PAT-003",
            "Memory Pressure",
            r"(?i)(memory|heap).*(pressure|exhausted|low|critical)|out.?of.?memory",
            PatternCategory::ResourcePressure,
        )
        .map(|p| p.with_severity(LogSeverity::Critical)),

        LogPattern::new(
            "PAT-004",
            "CPU Spike",
            r"(?i)(CPU|dataplane).*(spike|overload|100%|high.?utilization)",
            PatternCategory::ResourcePressure,
        )
        .map(|p| p.with_severity(LogSeverity::Warning)),

        LogPattern::new(
            "PAT-005",
            "Session Exhaustion",
            r"(?i)session.*(limit|exhausted|maximum|capacity)|no.?free.?sessions",
            PatternCategory::ResourcePressure,
        )
        .map(|p| p.with_severity(LogSeverity::Critical)),

        LogPattern::new(
            "PAT-006",
            "Crash/Panic",
            r"(?i)(crash|panic|fatal|core.?dump|segfault|exception)",
            PatternCategory::SystemError,
        )
        .map(|p| p.with_severity(LogSeverity::Critical)),

        LogPattern::new(
            "PAT-007",
            "Config Sync Failure",
            r"(?i)(config|configuration).*(sync|synchronization).*(fail|error|timeout)",
            PatternCategory::HaRelated,
        )
        .map(|p| p.with_severity(LogSeverity::Warning)),

        LogPattern::new(
            "PAT-008",
            "Interface Down",
            r"(?i)interface.*(down|failed|error)|link.?(down|failure)",
            PatternCategory::Connectivity,
        )
        .map(|p| p.with_severity(LogSeverity::Critical)),

        LogPattern::new(
            "PAT-009",
            "Routing Flap",
            r"(?i)(BGP|OSPF).*(neighbor|peer).*(down|flap|reset)|routing.*(change|update|flap)",
            PatternCategory::Connectivity,
        )
        .map(|p| p.with_severity(LogSeverity::Warning)),

        LogPattern::new(
            "PAT-010",
            "Descriptor Exhaustion",
            r"(?i)(descriptor|WQE|queue).*(exhausted|depleted|low)|no.?free.?descriptors",
            PatternCategory::ResourcePressure,
        )
        .map(|p| p.with_severity(LogSeverity::Critical)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG RING BUFFER
// ═══════════════════════════════════════════════════════════════════════════════

/// Ring buffer for log entries
pub struct LogRingBuffer {
    entries: VecDeque<LogEntry>,
    max_size: usize,
    /// Index for deduplication/cursor tracking
    cursor: HashMap<LogSource, String>,
}

impl LogRingBuffer {
    pub fn new(max_size: usize) -> Self {
        Self {
            entries: VecDeque::with_capacity(max_size),
            max_size,
            cursor: HashMap::new(),
        }
    }

    /// Push a new entry
    pub fn push(&mut self, entry: LogEntry) {
        self.entries.push_back(entry);
        while self.entries.len() > self.max_size {
            self.entries.pop_front();
        }
    }

    /// Get entries matching filters
    pub fn query(&self, filters: &[LogFilter]) -> Vec<&LogEntry> {
        self.entries
            .iter()
            .filter(|entry| filters.iter().all(|f| f.matches(entry)))
            .collect()
    }

    /// Get latest N entries
    pub fn latest(&self, count: usize) -> Vec<&LogEntry> {
        self.entries.iter().rev().take(count).collect()
    }

    /// Get entries since a timestamp
    pub fn since(&self, timestamp: DateTime<Utc>) -> Vec<&LogEntry> {
        self.entries
            .iter()
            .filter(|e| e.timestamp >= timestamp)
            .collect()
    }

    /// Get cursor for a source
    pub fn get_cursor(&self, source: LogSource) -> Option<&String> {
        self.cursor.get(&source)
    }

    /// Set cursor for a source
    pub fn set_cursor(&mut self, source: LogSource, cursor: String) {
        self.cursor.insert(source, cursor);
    }

    /// Entry count
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Clear all entries
    pub fn clear(&mut self) {
        self.entries.clear();
        self.cursor.clear();
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG LOOP ENGINE
// ═══════════════════════════════════════════════════════════════════════════════

/// Configuration for the log loop engine
#[derive(Debug, Clone)]
pub struct LogLoopConfig {
    /// Max entries per source
    pub buffer_size_per_source: usize,
    /// Poll intervals per source (seconds)
    pub poll_intervals: HashMap<LogSource, u64>,
    /// Patterns to match
    pub patterns: Vec<LogPattern>,
    /// Default filters
    pub default_filters: Vec<LogFilter>,
}

impl Default for LogLoopConfig {
    fn default() -> Self {
        let mut poll_intervals = HashMap::new();
        poll_intervals.insert(LogSource::System, 30);
        poll_intervals.insert(LogSource::Traffic, 60);
        poll_intervals.insert(LogSource::Threat, 30);
        poll_intervals.insert(LogSource::Config, 60);
        poll_intervals.insert(LogSource::Ha, 30);
        poll_intervals.insert(LogSource::Crash, 300);
        poll_intervals.insert(LogSource::Sysd, 300);

        Self {
            buffer_size_per_source: 2000,
            poll_intervals,
            patterns: builtin_log_patterns(),
            default_filters: Vec::new(),
        }
    }
}

/// Log loop engine
pub struct LogLoopEngine {
    device_id: String,
    config: LogLoopConfig,
    /// Ring buffers per source
    buffers: RwLock<HashMap<LogSource, LogRingBuffer>>,
    /// Active filters
    filters: RwLock<Vec<LogFilter>>,
    /// Broadcast channel for new log entries
    broadcast: broadcast::Sender<LogEntry>,
    /// Running state
    running: RwLock<bool>,
    /// Statistics
    stats: RwLock<LogLoopStats>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LogLoopStats {
    pub entries_processed: u64,
    pub patterns_matched: u64,
    pub entries_filtered: u64,
    pub errors: u64,
    pub last_poll: HashMap<String, DateTime<Utc>>,
}

impl LogLoopEngine {
    pub fn new(device_id: &str, config: LogLoopConfig) -> Self {
        let (broadcast, _) = broadcast::channel(1000);

        let mut buffers = HashMap::new();
        for source in [
            LogSource::System,
            LogSource::Traffic,
            LogSource::Threat,
            LogSource::Config,
            LogSource::Ha,
            LogSource::Crash,
            LogSource::Sysd,
        ] {
            buffers.insert(source, LogRingBuffer::new(config.buffer_size_per_source));
        }

        Self {
            device_id: device_id.to_string(),
            config,
            buffers: RwLock::new(buffers),
            filters: RwLock::new(Vec::new()),
            broadcast,
            running: RwLock::new(false),
            stats: RwLock::new(LogLoopStats::default()),
        }
    }

    /// Subscribe to log entries
    pub fn subscribe(&self) -> broadcast::Receiver<LogEntry> {
        self.broadcast.subscribe()
    }

    /// Process a raw log line
    pub fn process_log(&self, source: LogSource, line: &str, timestamp: Option<DateTime<Utc>>) {
        let severity = self.detect_severity(line);
        let mut entry = LogEntry::new(source, severity, line);
        entry.timestamp = timestamp.unwrap_or_else(Utc::now);

        // Check patterns
        for pattern in &self.config.patterns {
            if pattern.matches(line) {
                entry.pattern_match = Some(pattern.id.clone());
                if let Some(sev) = pattern.severity_override {
                    entry.severity = sev;
                }
                self.stats.write().patterns_matched += 1;
                break;
            }
        }

        // Apply filters
        let filters = self.filters.read();
        if filters.iter().all(|f| f.matches(&entry)) {
            // Store in buffer
            if let Some(buffer) = self.buffers.write().get_mut(&source) {
                buffer.push(entry.clone());
            }

            // Broadcast
            let _ = self.broadcast.send(entry);
            self.stats.write().entries_processed += 1;
        } else {
            self.stats.write().entries_filtered += 1;
        }
    }

    /// Detect severity from log text
    fn detect_severity(&self, text: &str) -> LogSeverity {
        let lower = text.to_lowercase();

        if lower.contains("critical") || lower.contains("fatal") || lower.contains("panic") {
            LogSeverity::Critical
        } else if lower.contains("error") || lower.contains("fail") {
            LogSeverity::Error
        } else if lower.contains("warn") {
            LogSeverity::Warning
        } else if lower.contains("debug") {
            LogSeverity::Debug
        } else {
            LogSeverity::Info
        }
    }

    /// Add a filter
    pub fn add_filter(&self, filter: LogFilter) {
        self.filters.write().push(filter);
    }

    /// Remove a filter by ID
    pub fn remove_filter(&self, id: &str) {
        self.filters.write().retain(|f| f.id != id);
    }

    /// Clear all filters
    pub fn clear_filters(&self) {
        self.filters.write().clear();
    }

    /// Get active filters
    pub fn get_filters(&self) -> Vec<LogFilter> {
        self.filters.read().clone()
    }

    /// Query logs with filters
    pub fn query(&self, source: Option<LogSource>, filters: &[LogFilter]) -> Vec<LogEntry> {
        let buffers = self.buffers.read();

        if let Some(src) = source {
            if let Some(buffer) = buffers.get(&src) {
                buffer.query(filters).into_iter().cloned().collect()
            } else {
                Vec::new()
            }
        } else {
            // Query all sources
            let mut results = Vec::new();
            for buffer in buffers.values() {
                results.extend(buffer.query(filters).into_iter().cloned());
            }
            // Sort by timestamp
            results.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
            results
        }
    }

    /// Get latest entries
    pub fn latest(&self, count: usize, source: Option<LogSource>) -> Vec<LogEntry> {
        let buffers = self.buffers.read();

        if let Some(src) = source {
            if let Some(buffer) = buffers.get(&src) {
                buffer.latest(count).into_iter().cloned().collect()
            } else {
                Vec::new()
            }
        } else {
            let mut results = Vec::new();
            for buffer in buffers.values() {
                results.extend(buffer.latest(count).into_iter().cloned());
            }
            results.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
            results.truncate(count);
            results
        }
    }

    /// Get statistics
    pub fn stats(&self) -> LogLoopStats {
        self.stats.read().clone()
    }

    /// Clear all buffers
    pub fn clear(&self) {
        for buffer in self.buffers.write().values_mut() {
            buffer.clear();
        }
    }

    /// Check if running
    pub fn is_running(&self) -> bool {
        *self.running.read()
    }

    /// Start the engine
    pub fn start(&self) {
        *self.running.write() = true;
    }

    /// Stop the engine
    pub fn stop(&self) {
        *self.running.write() = false;
    }

    /// Get buffer size for a source
    pub fn buffer_size(&self, source: LogSource) -> usize {
        self.buffers.read()
            .get(&source)
            .map(|b| b.len())
            .unwrap_or(0)
    }

    /// Get total buffer size
    pub fn total_buffer_size(&self) -> usize {
        self.buffers.read()
            .values()
            .map(|b| b.len())
            .sum()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_entry_creation() {
        let entry = LogEntry::new(LogSource::System, LogSeverity::Warning, "Test message")
            .with_module("test")
            .with_metadata("zone", "TRUST");

        assert_eq!(entry.severity, LogSeverity::Warning);
        assert_eq!(entry.module, Some("test".into()));
        assert_eq!(entry.metadata.get("zone"), Some(&"TRUST".to_string()));
    }

    #[test]
    fn test_log_filter_severity() {
        let filter = LogFilter {
            id: "f1".into(),
            label: "Critical only".into(),
            filter_type: LogFilterType::Severity(vec![LogSeverity::Critical]),
            enabled: true,
        };

        let critical_entry = LogEntry::new(LogSource::System, LogSeverity::Critical, "Critical!");
        let info_entry = LogEntry::new(LogSource::System, LogSeverity::Info, "Info");

        assert!(filter.matches(&critical_entry));
        assert!(!filter.matches(&info_entry));
    }

    #[test]
    fn test_log_filter_keyword() {
        let filter = LogFilter {
            id: "f1".into(),
            label: "PBP filter".into(),
            filter_type: LogFilterType::Keyword(vec!["PBP".into(), "packet buffer".into()]),
            enabled: true,
        };

        let match1 = LogEntry::new(LogSource::System, LogSeverity::Warning, "PBP activated");
        let match2 = LogEntry::new(LogSource::System, LogSeverity::Warning, "Packet buffer full");
        let no_match = LogEntry::new(LogSource::System, LogSeverity::Info, "Normal operation");

        assert!(filter.matches(&match1));
        assert!(filter.matches(&match2));
        assert!(!filter.matches(&no_match));
    }

    #[test]
    fn test_log_pattern_matching() {
        let patterns = builtin_log_patterns();
        let pbp_pattern = patterns.iter().find(|p| p.id == "PAT-001").unwrap();

        assert!(pbp_pattern.matches("Packet buffer protection activated"));
        assert!(pbp_pattern.matches("PBP triggered on zone TRUST"));
        assert!(!pbp_pattern.matches("Normal traffic flow"));
    }

    #[test]
    fn test_ring_buffer() {
        let mut buffer = LogRingBuffer::new(10);

        for i in 0..15 {
            buffer.push(LogEntry::new(
                LogSource::System,
                LogSeverity::Info,
                &format!("Entry {}", i),
            ));
        }

        assert_eq!(buffer.len(), 10);
        let latest = buffer.latest(3);
        assert_eq!(latest.len(), 3);
        assert!(latest[0].message.contains("14"));
    }

    #[test]
    fn test_log_loop_engine() {
        let engine = LogLoopEngine::new("fw-001", LogLoopConfig::default());

        engine.process_log(LogSource::System, "Normal info message", None);
        engine.process_log(LogSource::System, "PBP activated on zone TRUST", None);
        engine.process_log(LogSource::System, "Critical error occurred", None);

        let stats = engine.stats();
        assert_eq!(stats.entries_processed, 3);
        assert!(stats.patterns_matched >= 1); // PBP pattern should match

        let latest = engine.latest(10, None);
        assert_eq!(latest.len(), 3);
    }

    #[test]
    fn test_severity_detection() {
        let engine = LogLoopEngine::new("fw-001", LogLoopConfig::default());

        assert_eq!(engine.detect_severity("critical error"), LogSeverity::Critical);
        assert_eq!(engine.detect_severity("fatal exception"), LogSeverity::Critical);
        assert_eq!(engine.detect_severity("error: something failed"), LogSeverity::Error);
        assert_eq!(engine.detect_severity("warning: low memory"), LogSeverity::Warning);
        assert_eq!(engine.detect_severity("normal operation"), LogSeverity::Info);
    }
}
