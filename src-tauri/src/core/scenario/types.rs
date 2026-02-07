//! Scenario type definitions

use serde::{Deserialize, Serialize};

use crate::core::session::BucketType;
use crate::core::findings::Finding;

/// Parameter validation type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParameterValidation {
    /// IP address (IPv4 or IPv6)
    IpAddress,
    /// Port number (1-65535)
    Port,
    /// Zone name
    Zone,
    /// Interface name (e.g., ethernet1/1)
    Interface,
    /// Protocol number (6=TCP, 17=UDP)
    Protocol,
    /// Application name
    Application,
    /// Username
    User,
    /// URL category
    UrlCategory,
    /// Any non-empty string
    NonEmpty,
    /// Optional - can be empty
    Optional,
}

/// A command parameter that requires user input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandParameter {
    /// Parameter name (e.g., "source-ip")
    pub name: String,
    /// Display label for the UI
    pub label: String,
    /// Help text describing what to enter
    pub description: String,
    /// Placeholder text in the input field
    pub placeholder: String,
    /// Validation type
    pub validation: ParameterValidation,
    /// Whether this parameter is required
    pub required: bool,
    /// Default value if any
    pub default_value: Option<String>,
}

impl CommandParameter {
    /// Create a required IP address parameter
    pub fn ip(name: &str, label: &str, description: &str) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            description: description.into(),
            placeholder: "e.g., 192.168.1.100".into(),
            validation: ParameterValidation::IpAddress,
            required: true,
            default_value: None,
        }
    }

    /// Create a required port parameter
    pub fn port(name: &str, label: &str, description: &str) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            description: description.into(),
            placeholder: "e.g., 443".into(),
            validation: ParameterValidation::Port,
            required: true,
            default_value: None,
        }
    }

    /// Create a required zone parameter
    pub fn zone(name: &str, label: &str, description: &str) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            description: description.into(),
            placeholder: "e.g., trust, untrust".into(),
            validation: ParameterValidation::Zone,
            required: true,
            default_value: None,
        }
    }

    /// Create a protocol parameter (6=TCP, 17=UDP)
    pub fn protocol(name: &str, label: &str) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            description: "6 for TCP, 17 for UDP".into(),
            placeholder: "6".into(),
            validation: ParameterValidation::Protocol,
            required: true,
            default_value: Some("6".into()),
        }
    }

    /// Create an optional application parameter
    pub fn application(name: &str, label: &str) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            description: "Application name (optional but recommended)".into(),
            placeholder: "e.g., web-browsing, ssl".into(),
            validation: ParameterValidation::Application,
            required: false,
            default_value: None,
        }
    }

    /// Create an optional user parameter
    pub fn user(name: &str, label: &str) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            description: "Username (optional)".into(),
            placeholder: "e.g., domain\\user".into(),
            validation: ParameterValidation::User,
            required: false,
            default_value: None,
        }
    }

    /// Create an optional URL category parameter
    pub fn url_category(name: &str, label: &str) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            description: "URL category (optional)".into(),
            placeholder: "e.g., business-and-economy".into(),
            validation: ParameterValidation::UrlCategory,
            required: false,
            default_value: None,
        }
    }

    /// Create an interface parameter
    pub fn interface(name: &str, label: &str, description: &str) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            description: description.into(),
            placeholder: "e.g., ethernet1/1".into(),
            validation: ParameterValidation::Interface,
            required: true,
            default_value: None,
        }
    }

    /// Mark this parameter as optional
    pub fn optional(mut self) -> Self {
        self.required = false;
        self.validation = ParameterValidation::Optional;
        self
    }

    /// Set a default value
    pub fn with_default(mut self, value: &str) -> Self {
        self.default_value = Some(value.into());
        self
    }
}

/// Type of command in a scenario step
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScenarioCommand {
    /// Static command - runs as-is
    Static(String),

    /// Parameterized command - requires user input before execution
    Parameterized {
        /// Command template with placeholders like {source-ip}
        template: String,
        /// Parameters to collect from user
        parameters: Vec<CommandParameter>,
        /// Whether this command can be skipped
        skippable: bool,
        /// Reason shown if user chooses to skip
        skip_reason: Option<String>,
    },

    /// Dynamic command - enumerates items first, then runs command for each
    Dynamic {
        /// Command to enumerate items (e.g., "show interface all")
        enumerate_command: String,
        /// Regex pattern to extract items from output
        extract_pattern: String,
        /// Command template with {item} placeholder
        command_template: String,
        /// Description of what's being enumerated
        item_description: String,
    },
}

impl ScenarioCommand {
    /// Create a static command
    pub fn static_cmd(cmd: &str) -> Self {
        Self::Static(cmd.into())
    }

    /// Create a parameterized command
    pub fn parameterized(template: &str, parameters: Vec<CommandParameter>) -> Self {
        Self::Parameterized {
            template: template.into(),
            parameters,
            skippable: false,
            skip_reason: None,
        }
    }

    /// Create a skippable parameterized command
    pub fn parameterized_skippable(
        template: &str,
        parameters: Vec<CommandParameter>,
        skip_reason: &str,
    ) -> Self {
        Self::Parameterized {
            template: template.into(),
            parameters,
            skippable: true,
            skip_reason: Some(skip_reason.into()),
        }
    }

    /// Return the primary CLI command text for this command variant.
    pub fn command_text(&self) -> String {
        match self {
            Self::Static(s) => s.clone(),
            Self::Parameterized { template, .. } => template.clone(),
            Self::Dynamic { enumerate_command, .. } => enumerate_command.clone(),
        }
    }

    /// Create a dynamic command that enumerates interfaces
    pub fn enumerate_interfaces(command_template: &str) -> Self {
        Self::Dynamic {
            enumerate_command: "show interface all".into(),
            extract_pattern: r"^(ethernet\d+/\d+(?:\.\d+)?|ae\d+(?:\.\d+)?|loopback\.\d+|tunnel\.\d+|vlan\.\d+)".into(),
            command_template: command_template.into(),
            item_description: "interface".into(),
        }
    }
}

/// Scenario group identifiers (24 groups)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScenarioGroupId {
    // Palo Alto-Specific Groups (1-12)
    PacketProcessingPcp,
    DataplaneCpu,
    PacketBufferDescriptor,
    SessionTableCps,
    NatBehaviors,
    AppIdContentInspection,
    Decryption,
    LoggingImpact,
    PolicyEvaluation,
    HaTrafficEffects,
    InterfaceHardware,
    DiagnosticPitfalls,
    // Enterprise Network Groups (13-24)
    EntTrafficPerformance,
    EntSessionManagement,
    EntNatTranslation,
    EntDataplaneHealth,
    EntLoggingTelemetry,
    EntApplicationPatterns,
    EntPolicyBehavior,
    EntHighAvailability,
    EntInterfacePath,
    EntChangeInduced,
    EntFailureAmplification,
    EntDiagnosticConstraints,
}

impl ScenarioGroupId {
    /// Get display name
    pub fn name(&self) -> &'static str {
        match self {
            Self::PacketProcessingPcp => "Packet Processing & PCP",
            Self::DataplaneCpu => "Dataplane CPU & Core Utilization",
            Self::PacketBufferDescriptor => "Packet Buffer & Descriptor Exhaustion",
            Self::SessionTableCps => "Session Table & CPS",
            Self::NatBehaviors => "NAT-Specific Behaviors",
            Self::AppIdContentInspection => "App-ID & Content Inspection",
            Self::Decryption => "SSL/TLS Decryption",
            Self::LoggingImpact => "Logging & Log Processing Impact",
            Self::PolicyEvaluation => "Policy Evaluation & Rulebase Effects",
            Self::HaTrafficEffects => "HA Traffic Effects",
            Self::InterfaceHardware => "Interface & Hardware Interaction",
            Self::DiagnosticPitfalls => "Diagnostic & Visibility Pitfalls",
            Self::EntTrafficPerformance => "Traffic Performance & Flow Behavior",
            Self::EntSessionManagement => "Session & Connection Management",
            Self::EntNatTranslation => "NAT & Address Translation",
            Self::EntDataplaneHealth => "Firewall Dataplane Health",
            Self::EntLoggingTelemetry => "Logging & Telemetry Impact",
            Self::EntApplicationPatterns => "Application-Driven Traffic Patterns",
            Self::EntPolicyBehavior => "Policy Evaluation & Rule Behavior",
            Self::EntHighAvailability => "High Availability & Traffic Continuity",
            Self::EntInterfacePath => "Interface, Link & Path Behavior",
            Self::EntChangeInduced => "Change-Induced Traffic Issues",
            Self::EntFailureAmplification => "Failure Amplification & Cascades",
            Self::EntDiagnosticConstraints => "Diagnostic Constraints & Pitfalls",
        }
    }

    /// Get group color
    pub fn color(&self) -> &'static str {
        match self {
            Self::PacketProcessingPcp => "#ff0040",
            Self::DataplaneCpu => "#ff6b00",
            Self::PacketBufferDescriptor => "#ffcc00",
            Self::SessionTableCps => "#00d4ff",
            Self::NatBehaviors => "#8b5cf6",
            Self::AppIdContentInspection => "#00ff88",
            Self::Decryption => "#ff00ff",
            Self::LoggingImpact => "#ffa500",
            Self::PolicyEvaluation => "#4ade80",
            Self::HaTrafficEffects => "#00ffff",
            Self::InterfaceHardware => "#ef4444",
            Self::DiagnosticPitfalls => "#a855f7",
            Self::EntTrafficPerformance => "#3b82f6",
            Self::EntSessionManagement => "#22c55e",
            Self::EntNatTranslation => "#f97316",
            Self::EntDataplaneHealth => "#ec4899",
            Self::EntLoggingTelemetry => "#14b8a6",
            Self::EntApplicationPatterns => "#f59e0b",
            Self::EntPolicyBehavior => "#6366f1",
            Self::EntHighAvailability => "#84cc16",
            Self::EntInterfacePath => "#06b6d4",
            Self::EntChangeInduced => "#d946ef",
            Self::EntFailureAmplification => "#f43f5e",
            Self::EntDiagnosticConstraints => "#8b5cf6",
        }
    }

    /// Get group description
    pub fn description(&self) -> &'static str {
        match self {
            Self::PacketProcessingPcp => "Diagnose PCP packet loss, buffer protection, and packet control path issues",
            Self::DataplaneCpu => "Investigate dataplane CPU utilization and core distribution issues",
            Self::PacketBufferDescriptor => "Troubleshoot packet buffer and descriptor exhaustion scenarios",
            Self::SessionTableCps => "Analyze session table capacity and connections-per-second issues",
            Self::NatBehaviors => "Diagnose NAT translation, pool exhaustion, and policy issues",
            Self::AppIdContentInspection => "Investigate App-ID identification and content inspection delays",
            Self::Decryption => "Troubleshoot SSL/TLS decryption performance and certificate issues",
            Self::LoggingImpact => "Analyze logging backpressure and log forwarding impact on traffic",
            Self::PolicyEvaluation => "Investigate security policy evaluation performance",
            Self::HaTrafficEffects => "Troubleshoot HA failover and session synchronization issues",
            Self::InterfaceHardware => "Diagnose physical interface and hardware-related problems",
            Self::DiagnosticPitfalls => "Common diagnostic challenges and counter interpretation",
            Self::EntTrafficPerformance => "Enterprise traffic performance and flow behavior analysis",
            Self::EntSessionManagement => "Enterprise session and connection management issues",
            Self::EntNatTranslation => "Enterprise NAT and address translation problems",
            Self::EntDataplaneHealth => "Enterprise dataplane health and resource issues",
            Self::EntLoggingTelemetry => "Enterprise logging and telemetry impact analysis",
            Self::EntApplicationPatterns => "Enterprise application-driven traffic patterns",
            Self::EntPolicyBehavior => "Enterprise policy evaluation and rule behavior",
            Self::EntHighAvailability => "Enterprise HA and traffic continuity issues",
            Self::EntInterfacePath => "Enterprise interface, link, and path behavior",
            Self::EntChangeInduced => "Issues caused by configuration or environment changes",
            Self::EntFailureAmplification => "Cascading failures and amplification scenarios",
            Self::EntDiagnosticConstraints => "Enterprise diagnostic constraints and limitations",
        }
    }

    /// Get group icon name
    pub fn icon(&self) -> &'static str {
        match self {
            Self::PacketProcessingPcp => "Zap",
            Self::DataplaneCpu => "Cpu",
            Self::PacketBufferDescriptor => "Database",
            Self::SessionTableCps => "Network",
            Self::NatBehaviors => "ArrowLeftRight",
            Self::AppIdContentInspection => "Search",
            Self::Decryption => "Lock",
            Self::LoggingImpact => "FileText",
            Self::PolicyEvaluation => "Shield",
            Self::HaTrafficEffects => "RefreshCw",
            Self::InterfaceHardware => "HardDrive",
            Self::DiagnosticPitfalls => "AlertTriangle",
            Self::EntTrafficPerformance => "Activity",
            Self::EntSessionManagement => "Link",
            Self::EntNatTranslation => "Shuffle",
            Self::EntDataplaneHealth => "Heart",
            Self::EntLoggingTelemetry => "BarChart",
            Self::EntApplicationPatterns => "Layers",
            Self::EntPolicyBehavior => "FileCheck",
            Self::EntHighAvailability => "GitBranch",
            Self::EntInterfacePath => "Route",
            Self::EntChangeInduced => "GitCommit",
            Self::EntFailureAmplification => "AlertOctagon",
            Self::EntDiagnosticConstraints => "Eye",
        }
    }

    /// Get all group IDs
    pub fn all() -> Vec<ScenarioGroupId> {
        vec![
            Self::PacketProcessingPcp,
            Self::DataplaneCpu,
            Self::PacketBufferDescriptor,
            Self::SessionTableCps,
            Self::NatBehaviors,
            Self::AppIdContentInspection,
            Self::Decryption,
            Self::LoggingImpact,
            Self::PolicyEvaluation,
            Self::HaTrafficEffects,
            Self::InterfaceHardware,
            Self::DiagnosticPitfalls,
            Self::EntTrafficPerformance,
            Self::EntSessionManagement,
            Self::EntNatTranslation,
            Self::EntDataplaneHealth,
            Self::EntLoggingTelemetry,
            Self::EntApplicationPatterns,
            Self::EntPolicyBehavior,
            Self::EntHighAvailability,
            Self::EntInterfacePath,
            Self::EntChangeInduced,
            Self::EntFailureAmplification,
            Self::EntDiagnosticConstraints,
        ]
    }
}

/// Scenario complexity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScenarioComplexity {
    Low,
    Medium,
    High,
}

/// Scenario execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScenarioExecutionStatus {
    Pending,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

/// A diagnostic step in a scenario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioStep {
    pub order: u8,
    pub name: String,
    pub description: String,
    pub bucket_type: BucketType,
    /// Legacy static commands (use scenario_commands for new parameterized commands)
    #[serde(default)]
    pub commands: Vec<String>,
    /// New command types supporting parameters and dynamic enumeration
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scenario_commands: Vec<ScenarioCommand>,
    pub timeout_seconds: u64,
}

/// Builder for ScenarioStep to simplify creation
impl ScenarioStep {
    /// Create a new step with static commands
    pub fn new(
        order: u8,
        name: impl Into<String>,
        description: impl Into<String>,
        bucket_type: BucketType,
        commands: Vec<String>,
        timeout_seconds: u64,
    ) -> Self {
        Self {
            order,
            name: name.into(),
            description: description.into(),
            bucket_type,
            commands,
            scenario_commands: Vec::new(),
            timeout_seconds,
        }
    }

    /// Create a new step with scenario commands (parameterized/dynamic)
    pub fn with_scenario_commands(
        order: u8,
        name: impl Into<String>,
        description: impl Into<String>,
        bucket_type: BucketType,
        scenario_commands: Vec<ScenarioCommand>,
        timeout_seconds: u64,
    ) -> Self {
        Self {
            order,
            name: name.into(),
            description: description.into(),
            bucket_type,
            commands: Vec::new(),
            scenario_commands,
            timeout_seconds,
        }
    }
}

impl ScenarioStep {
    /// Get all commands, converting legacy commands to ScenarioCommand
    pub fn get_commands(&self) -> Vec<ScenarioCommand> {
        if !self.scenario_commands.is_empty() {
            self.scenario_commands.clone()
        } else {
            self.commands.iter().map(|c| ScenarioCommand::Static(c.clone())).collect()
        }
    }

    /// Check if this step requires user input
    pub fn requires_user_input(&self) -> bool {
        self.get_commands().iter().any(|cmd| {
            matches!(cmd, ScenarioCommand::Parameterized { .. })
        })
    }

    /// Check if this step has dynamic commands
    pub fn has_dynamic_commands(&self) -> bool {
        self.get_commands().iter().any(|cmd| {
            matches!(cmd, ScenarioCommand::Dynamic { .. })
        })
    }
}

/// A complete diagnostic scenario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub id: String,
    pub group_id: ScenarioGroupId,
    pub name: String,
    pub description: String,
    pub symptoms: Vec<String>,
    pub root_causes: Vec<String>,
    pub diagnostic_steps: Vec<ScenarioStep>,
    pub required_buckets: Vec<BucketType>,
    pub kb_articles: Vec<String>,
    pub estimated_duration_seconds: u64,
    pub complexity: ScenarioComplexity,
}

/// Scenario group summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioGroupSummary {
    pub id: ScenarioGroupId,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub color: String,
    pub scenario_count: usize,
}

/// Scenario summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioSummary {
    pub id: String,
    pub group_id: ScenarioGroupId,
    pub name: String,
    pub description: String,
    pub complexity: ScenarioComplexity,
    pub estimated_duration_seconds: u64,
    pub symptom_count: usize,
    pub step_count: usize,
}

/// Scenario execution state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioExecution {
    pub id: String,
    pub scenario_id: String,
    pub session_id: String,
    pub status: ScenarioExecutionStatus,
    pub current_step: u8,
    pub total_steps: u8,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub findings: Vec<Finding>,
    pub confidence_score: f64,
    pub execution_duration_ms: u64,
}

impl ScenarioExecution {
    /// Create a new execution
    pub fn new(scenario_id: String, session_id: String, total_steps: u8) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            scenario_id,
            session_id,
            status: ScenarioExecutionStatus::Pending,
            current_step: 0,
            total_steps,
            started_at: chrono::Utc::now(),
            completed_at: None,
            findings: Vec::new(),
            confidence_score: 0.0,
            execution_duration_ms: 0,
        }
    }
}
