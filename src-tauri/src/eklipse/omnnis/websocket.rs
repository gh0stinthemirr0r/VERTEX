//! WebSocket Streaming Module
//!
//! Handles real-time metric streaming to frontend clients.

use crate::eklipse::omnnis::types::*;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

/// WebSocket message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum WsMessage {
    /// Metric update from API or SSH
    MetricUpdate {
        session_id: String,
        metric: MetricSnapshot,
    },

    /// Batch metric update
    MetricBatch {
        session_id: String,
        metrics: Vec<MetricSnapshot>,
    },

    /// Warning triggered
    Warning {
        session_id: String,
        warning: EarlyWarning,
    },

    /// Warning resolved
    WarningResolved {
        session_id: String,
        warning_id: String,
    },

    /// Session state change
    SessionState {
        session_id: String,
        api_status: ChannelStatus,
        ssh_status: ChannelStatus,
    },

    /// Log loop result
    LogLoopResult {
        session_id: String,
        loop_id: String,
        iteration: u64,
        metrics: Vec<MetricSnapshot>,
        deltas: Vec<DeltaResult>,
    },

    /// Console output
    ConsoleOutput {
        session_id: String,
        entry: ConsoleEntry,
    },

    /// Time series data for charts
    TimeSeriesUpdate {
        session_id: String,
        metric_name: String,
        points: Vec<TimeSeriesPoint>,
    },

    /// Heartbeat/ping
    Ping {
        timestamp: DateTime<Utc>,
    },

    /// Pong response
    Pong {
        timestamp: DateTime<Utc>,
    },

    /// Error message
    Error {
        code: String,
        message: String,
    },

    /// Subscription confirmed
    Subscribed {
        session_id: String,
        topics: Vec<String>,
    },

    /// Unsubscription confirmed
    Unsubscribed {
        session_id: String,
        topics: Vec<String>,
    },
}

/// Time series point for charts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesPoint {
    pub timestamp: DateTime<Utc>,
    pub value: f64,
    pub predicted: bool,
}

/// WebSocket subscription topics
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WsTopic {
    /// All metrics for a session
    AllMetrics,
    /// Specific metric category
    Category(MetricCategory),
    /// Specific metric name
    Metric(String),
    /// Warnings only
    Warnings,
    /// Console output only
    Console,
    /// Log loop results
    LogLoops,
    /// Time series data for charts
    TimeSeries,
}

/// Client subscription state
#[derive(Debug, Clone)]
pub struct ClientSubscription {
    pub session_id: String,
    pub topics: Vec<WsTopic>,
    pub connected_at: DateTime<Utc>,
}

/// WebSocket Hub manages connections and message routing
pub struct WsHub {
    /// Broadcast sender for all messages
    broadcast_tx: broadcast::Sender<WsMessage>,
    /// Active client subscriptions (client_id -> subscription)
    subscriptions: Arc<RwLock<HashMap<String, ClientSubscription>>>,
    /// Message buffer for replay on reconnect
    message_buffer: Arc<RwLock<Vec<WsMessage>>>,
    /// Buffer size limit
    buffer_limit: usize,
}

impl WsHub {
    pub fn new() -> Self {
        let (broadcast_tx, _) = broadcast::channel(4096);

        Self {
            broadcast_tx,
            subscriptions: Arc::new(RwLock::new(HashMap::new())),
            message_buffer: Arc::new(RwLock::new(Vec::new())),
            buffer_limit: 1000,
        }
    }

    /// Subscribe to the broadcast channel
    pub fn subscribe(&self) -> broadcast::Receiver<WsMessage> {
        self.broadcast_tx.subscribe()
    }

    /// Register a new client
    pub async fn register_client(
        &self,
        client_id: String,
        session_id: String,
        topics: Vec<WsTopic>,
    ) {
        let subscription = ClientSubscription {
            session_id,
            topics,
            connected_at: Utc::now(),
        };

        self.subscriptions.write().await.insert(client_id, subscription);
    }

    /// Unregister a client
    pub async fn unregister_client(&self, client_id: &str) {
        self.subscriptions.write().await.remove(client_id);
    }

    /// Update client subscription topics
    pub async fn update_subscription(
        &self,
        client_id: &str,
        topics: Vec<WsTopic>,
    ) -> Result<(), String> {
        let mut subs = self.subscriptions.write().await;
        if let Some(sub) = subs.get_mut(client_id) {
            sub.topics = topics;
            Ok(())
        } else {
            Err(format!("Client not found: {}", client_id))
        }
    }

    /// Broadcast a message to all subscribers
    pub async fn broadcast(&self, message: WsMessage) {
        // Add to buffer
        let mut buffer = self.message_buffer.write().await;
        buffer.push(message.clone());
        if buffer.len() > self.buffer_limit {
            buffer.remove(0);
        }
        drop(buffer);

        // Send to broadcast channel
        let _ = self.broadcast_tx.send(message);
    }

    /// Send a metric update
    pub async fn send_metric(&self, session_id: String, metric: MetricSnapshot) {
        self.broadcast(WsMessage::MetricUpdate { session_id, metric }).await;
    }

    /// Send a batch of metrics
    pub async fn send_metric_batch(&self, session_id: String, metrics: Vec<MetricSnapshot>) {
        self.broadcast(WsMessage::MetricBatch { session_id, metrics }).await;
    }

    /// Send a warning
    pub async fn send_warning(&self, session_id: String, warning: EarlyWarning) {
        self.broadcast(WsMessage::Warning { session_id, warning }).await;
    }

    /// Send warning resolved
    pub async fn send_warning_resolved(&self, session_id: String, warning_id: String) {
        self.broadcast(WsMessage::WarningResolved { session_id, warning_id }).await;
    }

    /// Send session state update
    pub async fn send_session_state(
        &self,
        session_id: String,
        api_status: ChannelStatus,
        ssh_status: ChannelStatus,
    ) {
        self.broadcast(WsMessage::SessionState {
            session_id,
            api_status,
            ssh_status,
        }).await;
    }

    /// Send console output
    pub async fn send_console_output(&self, session_id: String, entry: ConsoleEntry) {
        self.broadcast(WsMessage::ConsoleOutput { session_id, entry }).await;
    }

    /// Send time series update
    pub async fn send_time_series(
        &self,
        session_id: String,
        metric_name: String,
        points: Vec<TimeSeriesPoint>,
    ) {
        self.broadcast(WsMessage::TimeSeriesUpdate {
            session_id,
            metric_name,
            points,
        }).await;
    }

    /// Get buffered messages for replay
    pub async fn get_buffered_messages(&self, limit: usize) -> Vec<WsMessage> {
        let buffer = self.message_buffer.read().await;
        buffer.iter().rev().take(limit).cloned().collect()
    }

    /// Get connected client count
    pub async fn client_count(&self) -> usize {
        self.subscriptions.read().await.len()
    }

    /// Check if a message matches a client's subscription
    pub fn matches_subscription(message: &WsMessage, subscription: &ClientSubscription) -> bool {
        // Extract session_id from message
        let msg_session_id = match message {
            WsMessage::MetricUpdate { session_id, .. } => Some(session_id),
            WsMessage::MetricBatch { session_id, .. } => Some(session_id),
            WsMessage::Warning { session_id, .. } => Some(session_id),
            WsMessage::WarningResolved { session_id, .. } => Some(session_id),
            WsMessage::SessionState { session_id, .. } => Some(session_id),
            WsMessage::LogLoopResult { session_id, .. } => Some(session_id),
            WsMessage::ConsoleOutput { session_id, .. } => Some(session_id),
            WsMessage::TimeSeriesUpdate { session_id, .. } => Some(session_id),
            WsMessage::Ping { .. } => return true, // Always match pings
            WsMessage::Pong { .. } => return true,
            WsMessage::Error { .. } => return true,
            WsMessage::Subscribed { session_id, .. } => Some(session_id),
            WsMessage::Unsubscribed { session_id, .. } => Some(session_id),
        };

        // Check session_id match
        if let Some(sid) = msg_session_id {
            if sid != &subscription.session_id {
                return false;
            }
        }

        // Check topic match
        for topic in &subscription.topics {
            match topic {
                WsTopic::AllMetrics => {
                    if matches!(message, WsMessage::MetricUpdate { .. } | WsMessage::MetricBatch { .. }) {
                        return true;
                    }
                }
                WsTopic::Warnings => {
                    if matches!(message, WsMessage::Warning { .. } | WsMessage::WarningResolved { .. }) {
                        return true;
                    }
                }
                WsTopic::Console => {
                    if matches!(message, WsMessage::ConsoleOutput { .. }) {
                        return true;
                    }
                }
                WsTopic::LogLoops => {
                    if matches!(message, WsMessage::LogLoopResult { .. }) {
                        return true;
                    }
                }
                WsTopic::TimeSeries => {
                    if matches!(message, WsMessage::TimeSeriesUpdate { .. }) {
                        return true;
                    }
                }
                WsTopic::Category(cat) => {
                    if let WsMessage::MetricUpdate { metric, .. } = message {
                        if &metric.category == cat {
                            return true;
                        }
                    }
                }
                WsTopic::Metric(name) => {
                    if let WsMessage::MetricUpdate { metric, .. } = message {
                        if &metric.name == name {
                            return true;
                        }
                    }
                }
            }
        }

        false
    }
}

impl Default for WsHub {
    fn default() -> Self {
        Self::new()
    }
}
