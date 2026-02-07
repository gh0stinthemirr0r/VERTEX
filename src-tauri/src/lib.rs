//! PA-TACENG - Enterprise Firewall Diagnostics Platform
//!
//! Rust backend for the Tauri 2.0 desktop application providing comprehensive
//! diagnostics for Palo Alto Networks firewalls with 46 diagnostic buckets
//! across 8 tiers and 115+ automated troubleshooting scenarios.

pub mod error;
pub mod ssh;
pub mod core;
pub mod parsers;
pub mod commands;
pub mod pa_diag;
pub mod analysis;
pub mod reporting;
pub mod zone_mapr;
pub mod pa;
pub mod shared;
pub mod database;
pub mod ghostsuite;
pub mod utilities;
pub mod ghost;
pub mod system_lock;
pub mod eklipse;
pub mod security;

use commands::session::AppState;
use commands::scenario::ScenarioState;
use commands::panorama::PanoramaState;
use commands::pagen::PaGenState;
use zone_mapr::ZoneMaprState;
use pa::TechAnalyzerState;
use ghostsuite::GhostSuiteState;
use ghostsuite::surveyor::SurveyorState;
use ghostsuite::ghostmap::GhostMapState;
use ghostsuite::ghostperf::GhostPerfState;
use eklipse::firesight_commands::FiresightState;
use eklipse::omnnis::commands::OmnnisState;
use std::sync::Arc;
use tauri::Manager;

/// Initialize and run the Tauri application
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("pa_taceng=debug".parse().unwrap())
                .add_directive("russh=warn".parse().unwrap())
        )
        .init();

    tracing::info!("Starting PA-TACENG v{}", env!("CARGO_PKG_VERSION"));

    // Initialize health monitoring
    commands::health::init_health();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            // Initialize system lock listener for auto-lock on OS lock
            system_lock::init_system_lock_listener(app.handle().clone());

            // Initialize PA-GEN state with app data directory for persistence
            let pagen_state = app.state::<Arc<PaGenState>>();
            if let Ok(app_data_dir) = app.path().app_data_dir() {
                if let Err(e) = pagen_state.initialize(app_data_dir) {
                    tracing::error!("Failed to initialize PA-GEN state: {}", e);
                }
            }

            Ok(())
        })
        .manage(AppState::default())
        .manage(ScenarioState::default())
        .manage(Arc::new(PanoramaState::new()))
        .manage(Arc::new(PaGenState::new()))
        .manage(Arc::new(ZoneMaprState::new()))
        .manage(Arc::new(TechAnalyzerState::new()))
        .manage(Arc::new(GhostSuiteState::new()))
        .manage(Arc::new(SurveyorState::default()))
        .manage(Arc::new(GhostMapState::default()))
        .manage(Arc::new(GhostPerfState::default()))
        .manage(pa_diag::commands::SshClientState::default())
        .manage(pa_diag::diagnostics::DiagnosticState::default())
        .manage(FiresightState::default())
        .manage(Arc::new(OmnnisState::new()))
        .manage(Arc::new(security::RateLimitState::new()))
        .manage(Arc::new(security::LockoutState::new()))
        .manage(pa::request_engine::RequestEngineState::default())
        .manage(Arc::new(commands::cntrl::CntrlAnalysisState::default()))
        .manage(Arc::new(pa::simulation::PhantomState::default()))
        .manage(Arc::new(commands::transformations::TransformationState::default()))
        .manage(Arc::new(ghostsuite::vault_manager::VaultManagerState::default()))
        .manage(Arc::new(ghostsuite::ghostwake::GhostWakeState::default()))
        .manage(Arc::new(ghostsuite::ghostapi::GhostApiState::default()))
        .manage(Arc::new(ghostsuite::ghostipam::GhostIpamState::default()))
        .manage(Arc::new(ghostsuite::ghostlog::GhostLogState::default()))
        .manage(Arc::new(ghostsuite::ghostcert::GhostCertState::default()))
        .manage(Arc::new(ghostsuite::ghosttopo::GhostTopoState::default()))
        .manage(Arc::new(ghostsuite::ghostflow::GhostFlowState::default()))
        .manage(Arc::new(ghostsuite::ghostpcap::GhostPcapState::default()))
        .manage(Arc::new(ghostsuite::ghostauto::GhostAutoState::default()))
        .manage(Arc::new(pa::sdwan::SdwanState::default()))
        .manage(Arc::new(pa::prisma_access::PrismaAccessState::default()))
        .invoke_handler(tauri::generate_handler![
            // Session commands
            commands::session::connect,
            commands::session::disconnect,
            commands::session::list_sessions,
            commands::session::get_session,
            // Diagnostic commands
            commands::diagnostic::execute_command,
            commands::diagnostic::get_system_info,
            commands::diagnostic::get_findings,
            commands::diagnostic::list_buckets,
            // Scenario commands
            commands::scenario::get_scenario_groups,
            commands::scenario::get_group_scenarios,
            commands::scenario::get_scenario,
            commands::scenario::search_scenarios,
            commands::scenario::run_scenario,
            commands::scenario::get_execution,
            commands::scenario::cancel_scenario,
            commands::scenario::list_executions,
            commands::scenario::list_scenarios,
            // Report commands
            commands::report::generate_pdf,
            commands::report::generate_excel,
            commands::report::export_json,
            commands::report::export_servicenow,
            // PA-DIAG commands
            pa_diag::commands::connect_firewall,
            pa_diag::commands::disconnect_firewall,
            pa_diag::commands::get_connection_status,
            pa_diag::commands::run_baseline_diagnostics,
            pa_diag::commands::run_loop_diagnostics,
            pa_diag::commands::stop_diagnostics,
            pa_diag::commands::get_log_path,
            pa_diag::commands::pa_diag_get_log_directory,
            pa_diag::commands::pa_diag_open_log_directory,
            pa_diag::commands::export_logs,
            pa_diag::commands::open_file,
            pa_diag::commands::open_folder,
            // PA-DIAG V2 analysis commands
            pa_diag::commands_v2::run_analysis_v2,
            pa_diag::commands_v2::get_analysis_summary_v2,
            pa_diag::commands_v2::export_analysis_v2,
            pa_diag::commands_v2::export_all_analysis_v2,
            pa_diag::commands_v2::get_metric_details_v2,
            pa_diag::commands_v2::get_correlations_v2,
            pa_diag::commands_v2::check_tac_escalation_v2,
            // Panorama integration commands
            commands::panorama::set_panorama_config,
            commands::panorama::get_panorama_config,
            commands::panorama::clear_panorama_config,
            commands::panorama::get_managed_firewalls,
            // PA-GEN commands
            commands::pagen::pagen_initialize,
            commands::pagen::pagen_validate_input,
            commands::pagen::pagen_test_connectivity,
            commands::pagen::pagen_generate_key,
            commands::pagen::pagen_list_connections,
            commands::pagen::pagen_get_connection,
            commands::pagen::pagen_delete_connection,
            commands::pagen::pagen_set_default,
            commands::pagen::pagen_get_default,
            commands::pagen::pagen_get_default_api_key,
            commands::pagen::pagen_validate_connection,
            commands::pagen::pagen_update_connection,
            commands::pagen::pagen_clear_default,
            // PA-GEN Connection Manager commands
            commands::pagen::pagen_update_connection_settings,
            commands::pagen::pagen_clone_connection,
            commands::pagen::pagen_regenerate_key,
            commands::pagen::pagen_export_connections,
            commands::pagen::pagen_import_connections,
            commands::pagen::pagen_search_connections,
            commands::pagen::pagen_health_check_all,
            // PA-GEN Group commands
            commands::pagen::pagen_list_groups,
            commands::pagen::pagen_create_group,
            commands::pagen::pagen_update_group,
            commands::pagen::pagen_delete_group,
            commands::pagen::pagen_move_to_group,
            commands::pagen::pagen_add_tags,
            commands::pagen::pagen_remove_tags,
            commands::pagen::pagen_get_all_tags,
            // Vault Protection commands
            commands::pagen::vault_enable_protection,
            commands::pagen::vault_disable_protection,
            commands::pagen::vault_get_protection_status,
            commands::pagen::vault_restore_protection,
            // PA-CNTRL commands - Panorama Dashboard / Panopticus
            commands::cntrl::cntrl_get_device_health,
            commands::cntrl::cntrl_get_org_health,
            commands::cntrl::cntrl_get_panorama_info,
            // PA-CNTRL commands - Panorama Inventory
            commands::cntrl::cntrl_get_managed_firewalls,
            commands::cntrl::cntrl_get_device_groups,
            commands::cntrl::cntrl_get_templates,
            commands::cntrl::cntrl_get_template_stacks,
            // PA-CNTRL commands - Policy Browser
            commands::cntrl::cntrl_get_security_rules,
            commands::cntrl::cntrl_get_nat_rules,
            commands::cntrl::cntrl_get_qos_rules,
            commands::cntrl::cntrl_get_decryption_rules,
            commands::cntrl::cntrl_get_auth_rules,
            // PA-CNTRL commands - Policy Hygiene
            commands::cntrl::cntrl_analyze_hygiene,
            commands::cntrl::cntrl_get_hygiene_recommendations,
            // PA-CNTRL commands - Policy Density
            commands::cntrl::cntrl_get_policy_density,
            // PA-CNTRL commands - Dominion (Device Group Hierarchy)
            commands::cntrl::cntrl_analyze_dominion,
            commands::cntrl::cntrl_get_device_group_members,
            // PA-CNTRL commands - Hitmap 360
            commands::cntrl::cntrl_get_hitmap_analysis,
            commands::cntrl::cntrl_get_cold_rules,
            commands::cntrl::cntrl_get_rule_hit_history,
            // PA-CNTRL commands - Overlap/Shadow Analysis
            commands::cntrl::cntrl_analyze_overlap,
            commands::cntrl::cntrl_get_shadowed_rules,
            // PA-CNTRL commands - Blast Radius
            commands::cntrl::cntrl_analyze_blast_radius,
            commands::cntrl::cntrl_get_attack_paths,
            // PA-CNTRL commands - Route Sentry
            commands::cntrl::cntrl_get_routing_analysis,
            commands::cntrl::cntrl_get_bgp_analysis,
            commands::cntrl::cntrl_get_ospf_analysis,
            commands::cntrl::cntrl_detect_route_drift,
            // PA-CNTRL commands - Session Oracle
            commands::cntrl::cntrl_search_sessions,
            commands::cntrl::cntrl_get_session_details,
            commands::cntrl::cntrl_analyze_sessions,
            commands::cntrl::cntrl_get_top_talkers,
            // PA-CNTRL commands - Timewarp (Config Backup/Restore)
            commands::cntrl::cntrl_get_config_snapshots,
            commands::cntrl::cntrl_create_config_snapshot,
            commands::cntrl::cntrl_compare_configs,
            commands::cntrl::cntrl_restore_config,
            // PA-CNTRL commands - Policy Enumeration
            commands::cntrl::cntrl_enumerate_nat_path,
            commands::cntrl::cntrl_enumerate_security_path,
            // PA-CNTRL commands - PAN-OS Lifecycle
            commands::cntrl::cntrl_get_lifecycle_info,
            commands::cntrl::cntrl_get_upgrade_recommendations,
            // PA-CNTRL commands - Health Monitor
            commands::cntrl::cntrl_get_health_metrics,
            commands::cntrl::cntrl_get_system_alerts,
            // PA-CNTRL commands - Syslog
            commands::cntrl::cntrl_get_syslog_config,
            commands::cntrl::cntrl_get_log_forwarding_profiles,
            // PA-CNTRL commands - Logr
            commands::cntrl::cntrl_search_traffic_logs,
            commands::cntrl::cntrl_search_threat_logs,
            commands::cntrl::cntrl_search_system_logs,
            commands::cntrl::cntrl_get_log_statistics,
            // PA-CNTRL commands - Policy Forge
            commands::cntrl::cntrl_create_security_rule,
            commands::cntrl::cntrl_update_security_rule,
            commands::cntrl::cntrl_delete_security_rule,
            commands::cntrl::cntrl_move_rule,
            commands::cntrl::cntrl_clone_rule,
            // PA-CNTRL commands - Commit
            commands::cntrl::cntrl_commit_panorama,
            commands::cntrl::cntrl_push_to_devices,
            commands::cntrl::cntrl_get_job_status,
            // PA-CNTRL commands - Objects
            commands::cntrl::cntrl_get_address_objects,
            commands::cntrl::cntrl_get_address_groups,
            commands::cntrl::cntrl_get_service_objects,
            commands::cntrl::cntrl_get_service_groups,
            commands::cntrl::cntrl_get_zones,
            commands::cntrl::cntrl_get_applications,
            commands::cntrl::cntrl_get_application_groups,
            // PA-CNTRL commands - Security Profiles
            commands::cntrl::cntrl_get_security_profile_groups,
            commands::cntrl::cntrl_get_antivirus_profiles,
            commands::cntrl::cntrl_get_vulnerability_profiles,
            commands::cntrl::cntrl_get_url_filtering_profiles,
            // Security profile commands (anti-spyware/wildfire/file-blocking/decryption/DNS/DLP)
            commands::cntrl::cntrl_get_anti_spyware_profiles,
            commands::cntrl::cntrl_get_wildfire_profiles,
            commands::cntrl::cntrl_get_file_blocking_profiles,
            commands::cntrl::cntrl_get_decryption_profiles,
            commands::cntrl::cntrl_get_dns_security_profiles,
            commands::cntrl::cntrl_get_dlp_profiles,
            // HA management commands
            commands::cntrl::cntrl_get_ha_status,
            commands::cntrl::cntrl_ha_suspend,
            commands::cntrl::cntrl_ha_resume,
            // Policy Forge transformation sets (docs/06 A4.1)
            commands::transformations::forge_list_transformation_sets,
            commands::transformations::forge_create_transformation_set,
            commands::transformations::forge_get_transformation_set,
            commands::transformations::forge_delete_transformation_set,
            commands::transformations::forge_add_transformation,
            commands::transformations::forge_remove_transformation,
            commands::transformations::forge_validate_transformation_set,
            commands::transformations::forge_diff_transformation_set,
            commands::transformations::forge_simulate_transformation_set,
            commands::transformations::forge_execute_transformation_set,
            commands::transformations::forge_rollback_transformation_set,
            commands::transformations::forge_export_transformation_set,
            commands::transformations::forge_import_transformation_set,
            commands::transformations::forge_merge_transformation_sets,
            commands::transformations::forge_split_transformation_set,
            commands::transformations::forge_set_approval,
            // User-ID / Identity (W9 workspace)
            commands::identity::cntrl_userid_mappings,
            commands::identity::cntrl_userid_agents,
            commands::identity::cntrl_userid_groups,
            commands::identity::cntrl_userid_directory,
            commands::identity::cntrl_userid_stats,
            commands::identity::cntrl_userid_dependent_rules,
            // Deep routing (W5 Routing workspace)
            commands::routing::routing_bgp_detail,
            commands::routing::routing_bgp_rib,
            commands::routing::routing_ospf_detail,
            commands::routing::routing_ospf_lsdb,
            commands::routing::routing_policy,
            commands::routing::routing_capacity,
            commands::cntrl::cntrl_hygiene_analysis,
            commands::cntrl::cntrl_route_sentry_analysis,
            commands::cntrl::cntrl_route_sentry_snapshot,
            commands::cntrl::cntrl_route_sentry_topology,
            commands::cntrl::cntrl_route_sentry_flaps,
            commands::cntrl::cntrl_get_session_filters,
            commands::cntrl::cntrl_save_session_filter,
            commands::cntrl::cntrl_delete_session_filter,
            commands::cntrl::cntrl_acknowledge_drift,
            commands::cntrl::cntrl_get_config_snapshot,
            commands::cntrl::cntrl_export_config_snapshot,
            commands::cntrl::cntrl_lock_config_snapshot,
            commands::cntrl::cntrl_annotate_config_snapshot,
            commands::cntrl::cntrl_set_baseline_snapshot,
            commands::cntrl::cntrl_delete_config_snapshot,
            commands::cntrl::cntrl_replay_config_snapshot,
            commands::cntrl::cntrl_get_rollback_status,
            commands::cntrl::cntrl_detect_config_drift,
            commands::cntrl::cntrl_generate_rollback_plan,
            commands::cntrl::cntrl_ha_failover,
            commands::cntrl::cntrl_ha_suspend,
            commands::cntrl::cntrl_ha_resume,
            commands::cntrl::cntrl_ha_make_active,
            // License usage
            commands::cntrl::cntrl_get_license_usage,
            // Logr commands (CNTRL > Logr log analysis)
            commands::cntrl::cntrl_logr_run_analysis,
            commands::cntrl::cntrl_logr_analysis_live,
            commands::cntrl::cntrl_logr_logs_live,
            commands::cntrl::cntrl_logr_purge_rules,
            commands::cntrl::cntrl_logr_purge_history,
            commands::cntrl::cntrl_logr_get_history,
            // Request Engine commands (CNTRL > Request Engine)
            pa::request_engine::request_engine_init,
            pa::request_engine::request_engine_init_palo_alto,
            pa::request_engine::request_engine_analyze,
            pa::request_engine::request_engine_process,
            pa::request_engine::request_engine_resolve_host,
            pa::request_engine::request_engine_update_zones,
            pa::request_engine::request_engine_get_config,
            pa::request_engine::request_engine_palo_alto_status,
            pa::request_engine::request_engine_prefetch_palo_alto,
            // Phantom commands (CNTRL > Phantom policy simulator)
            pa::simulation::phantom_status,
            pa::simulation::phantom_load_config,
            pa::simulation::phantom_config_stats,
            pa::simulation::phantom_zones,
            pa::simulation::phantom_simulate,
            // Specter commands (CNTRL > Specter object search + impact)
            pa::specter::specter_status,
            pa::specter::specter_search,
            pa::specter::specter_impact,
            pa::specter::specter_unused,
            // GhostVault commands (secrets manager)
            ghostsuite::vault_manager::vault_status,
            ghostsuite::vault_manager::vault_create,
            ghostsuite::vault_manager::vault_unlock,
            ghostsuite::vault_manager::vault_lock,
            ghostsuite::vault_manager::vault_list_secrets,
            ghostsuite::vault_manager::vault_add_secret,
            ghostsuite::vault_manager::vault_get_secret,
            ghostsuite::vault_manager::vault_delete_secret,
            ghostsuite::vault_manager::vault_search_secrets,
            ghostsuite::vault_manager::vault_get_audit_log,
            // GhostWake commands (Wake-on-LAN)
            ghostsuite::ghostwake::ghostwake_get_devices,
            ghostsuite::ghostwake::ghostwake_add_device,
            ghostsuite::ghostwake::ghostwake_update_device,
            ghostsuite::ghostwake::ghostwake_delete_device,
            ghostsuite::ghostwake::ghostwake_wake_device,
            ghostsuite::ghostwake::ghostwake_wake_mac,
            ghostsuite::ghostwake::ghostwake_wake_group,
            ghostsuite::ghostwake::ghostwake_get_groups,
            ghostsuite::ghostwake::ghostwake_add_group,
            ghostsuite::ghostwake::ghostwake_delete_group,
            ghostsuite::ghostwake::ghostwake_get_history,
            ghostsuite::ghostwake::ghostwake_clear_history,
            ghostsuite::ghostwake::ghostwake_check_all_status,
            // GhostAPI commands (REST client)
            ghostsuite::ghostapi::ghostapi_get_default_request,
            ghostsuite::ghostapi::ghostapi_get_environments,
            ghostsuite::ghostapi::ghostapi_set_active_environment,
            ghostsuite::ghostapi::ghostapi_execute_request,
            ghostsuite::ghostapi::ghostapi_get_history,
            ghostsuite::ghostapi::ghostapi_clear_history,
            ghostsuite::ghostapi::ghostapi_generate_code,
            // GhostIPAM commands (IP address management)
            ghostsuite::ghostipam::ghostipam_get_stats,
            ghostsuite::ghostipam::ghostipam_get_subnet_tree,
            ghostsuite::ghostipam::ghostipam_create_subnet,
            ghostsuite::ghostipam::ghostipam_delete_subnet,
            ghostsuite::ghostipam::ghostipam_find_next_available_ip,
            ghostsuite::ghostipam::ghostipam_create_ip_address,
            ghostsuite::ghostipam::ghostipam_delete_ip_address,
            ghostsuite::ghostipam::ghostipam_create_vlan,
            ghostsuite::ghostipam::ghostipam_delete_vlan,
            ghostsuite::ghostipam::ghostipam_create_device,
            ghostsuite::ghostipam::ghostipam_delete_device,
            ghostsuite::ghostipam::ghostipam_create_rack,
            ghostsuite::ghostipam::ghostipam_delete_rack,
            ghostsuite::ghostipam::ghostipam_create_location,
            ghostsuite::ghostipam::ghostipam_delete_location,
            ghostsuite::ghostipam::ghostipam_list_subnets,
            ghostsuite::ghostipam::ghostipam_list_vlans,
            ghostsuite::ghostipam::ghostipam_list_ips,
            ghostsuite::ghostipam::ghostipam_list_devices,
            ghostsuite::ghostipam::ghostipam_list_racks,
            ghostsuite::ghostipam::ghostipam_list_locations,
            // GhostLog commands (log aggregation)
            ghostsuite::ghostlog::ghostlog_get_status,
            ghostsuite::ghostlog::ghostlog_get_stats,
            ghostsuite::ghostlog::ghostlog_search,
            ghostsuite::ghostlog::ghostlog_get_severities,
            ghostsuite::ghostlog::ghostlog_get_facilities,
            ghostsuite::ghostlog::ghostlog_add_input,
            ghostsuite::ghostlog::ghostlog_remove_input,
            ghostsuite::ghostlog::ghostlog_start_inputs,
            ghostsuite::ghostlog::ghostlog_stop_inputs,
            ghostsuite::ghostlog::ghostlog_get_patterns,
            ghostsuite::ghostlog::ghostlog_get_anomalies,
            ghostsuite::ghostlog::ghostlog_get_alert_rules,
            ghostsuite::ghostlog::ghostlog_add_alert_rule,
            ghostsuite::ghostlog::ghostlog_remove_alert_rule,
            ghostsuite::ghostlog::ghostlog_set_alert_enabled,
            ghostsuite::ghostlog::ghostlog_get_alert_events,
            // GhostCert commands (certificate management)
            ghostsuite::ghostcert::ghostcert_get_stats,
            ghostsuite::ghostcert::ghostcert_get_endpoints,
            ghostsuite::ghostcert::ghostcert_add_endpoint,
            ghostsuite::ghostcert::ghostcert_delete_endpoint,
            ghostsuite::ghostcert::ghostcert_quick_scan,
            ghostsuite::ghostcert::ghostcert_get_certificates,
            ghostsuite::ghostcert::ghostcert_parse_certificate,
            ghostsuite::ghostcert::ghostcert_import_certificate,
            ghostsuite::ghostcert::ghostcert_get_expiring_certificates,
            ghostsuite::ghostcert::ghostcert_get_alerts,
            ghostsuite::ghostcert::ghostcert_acknowledge_alert,
            ghostsuite::ghostcert::ghostcert_analyze_cipher,
            ghostsuite::ghostcert::ghostcert_get_recommended_ciphers,
            // GhostTopo commands (topology mapping)
            ghostsuite::ghosttopo::ghosttopo_list_topologies,
            ghostsuite::ghosttopo::ghosttopo_new_topology,
            ghostsuite::ghosttopo::ghosttopo_get_topology,
            ghostsuite::ghosttopo::ghosttopo_save_topology,
            ghostsuite::ghosttopo::ghosttopo_delete_topology,
            ghostsuite::ghosttopo::ghosttopo_search_nodes,
            ghostsuite::ghosttopo::ghosttopo_find_path,
            ghostsuite::ghosttopo::ghosttopo_list_racks,
            ghostsuite::ghosttopo::ghosttopo_generate_racks,
            ghostsuite::ghosttopo::ghosttopo_get_rack_svg,
            ghostsuite::ghosttopo::ghosttopo_export_topology_string,
            ghostsuite::ghosttopo::ghosttopo_load_topology,
            ghostsuite::ghosttopo::ghosttopo_get_catalyst_settings,
            ghostsuite::ghosttopo::ghosttopo_save_catalyst_settings,
            ghostsuite::ghosttopo::ghosttopo_get_catalyst_topology,
            // GhostFlow commands (NetFlow/sFlow)
            ghostsuite::ghostflow::ghostflow_get_dashboard,
            ghostsuite::ghostflow::ghostflow_list_collectors,
            ghostsuite::ghostflow::ghostflow_create_collector,
            ghostsuite::ghostflow::ghostflow_delete_collector,
            ghostsuite::ghostflow::ghostflow_start_collector,
            ghostsuite::ghostflow::ghostflow_stop_collector,
            ghostsuite::ghostflow::ghostflow_get_top_sources,
            ghostsuite::ghostflow::ghostflow_get_top_destinations,
            ghostsuite::ghostflow::ghostflow_get_top_applications,
            ghostsuite::ghostflow::ghostflow_get_top_conversations,
            ghostsuite::ghostflow::ghostflow_get_top_ports,
            ghostsuite::ghostflow::ghostflow_get_anomalies,
            ghostsuite::ghostflow::ghostflow_resolve_anomaly,
            // GhostPCAP commands (packet capture)
            ghostsuite::ghostpcap::ghostpcap_list_sessions,
            ghostsuite::ghostpcap::ghostpcap_open_file,
            ghostsuite::ghostpcap::ghostpcap_get_session,
            ghostsuite::ghostpcap::ghostpcap_close_session,
            ghostsuite::ghostpcap::ghostpcap_get_packets,
            ghostsuite::ghostpcap::ghostpcap_get_packet,
            ghostsuite::ghostpcap::ghostpcap_get_packet_bytes,
            ghostsuite::ghostpcap::ghostpcap_get_flows,
            ghostsuite::ghostpcap::ghostpcap_get_endpoints,
            ghostsuite::ghostpcap::ghostpcap_get_protocol_stats,
            ghostsuite::ghostpcap::ghostpcap_get_io_graph,
            ghostsuite::ghostpcap::ghostpcap_get_coloring_rules,
            // GhostAuto commands (network automation)
            ghostsuite::ghostauto::ghostauto_list_devices,
            ghostsuite::ghostauto::ghostauto_create_device,
            ghostsuite::ghostauto::ghostauto_delete_device,
            ghostsuite::ghostauto::ghostauto_list_groups,
            ghostsuite::ghostauto::ghostauto_list_credentials,
            ghostsuite::ghostauto::ghostauto_create_credential,
            ghostsuite::ghostauto::ghostauto_delete_credential,
            ghostsuite::ghostauto::ghostauto_list_playbooks,
            ghostsuite::ghostauto::ghostauto_list_jobs,
            ghostsuite::ghostauto::ghostauto_start_job,
            ghostsuite::ghostauto::ghostauto_test_device_connection,
            ghostsuite::ghostauto::ghostauto_cancel_job,
            ghostsuite::ghostauto::ghostauto_list_backups,
            ghostsuite::ghostauto::ghostauto_backup_device,
            ghostsuite::ghostauto::ghostauto_get_stats,
            ghostsuite::ghostauto::ghostauto_list_audit_entries,
            // Prisma SD-WAN (ION) commands
            pa::sdwan::sdwan_configure,
            pa::sdwan::sdwan_test_connection,
            pa::sdwan::sdwan_get_elements,
            pa::sdwan::sdwan_get_sites,
            pa::sdwan::sdwan_get_wan_links,
            pa::sdwan::sdwan_get_path_metrics,
            pa::sdwan::sdwan_get_app_metrics,
            pa::sdwan::sdwan_get_policies,
            pa::sdwan::sdwan_get_circuit_health,
            pa::sdwan::sdwan_get_alerts,
            pa::sdwan::sdwan_get_tni_status,
            pa::sdwan::sdwan_get_dashboard,
            pa::sdwan::sdwan_get_element_detail,
            pa::sdwan::sdwan_get_interfaces,
            pa::sdwan::sdwan_get_element_events,
            // Prisma Access commands
            pa::prisma_access::prisma_access_configure,
            pa::prisma_access::prisma_access_test_connection,
            pa::prisma_access::prisma_access_get_infrastructure,
            pa::prisma_access::prisma_access_get_remote_networks,
            pa::prisma_access::prisma_access_get_mobile_users,
            pa::prisma_access::prisma_access_get_bandwidth,
            pa::prisma_access::prisma_access_get_alerts,
            pa::prisma_access::prisma_access_get_ike_gateways,
            pa::prisma_access::prisma_access_get_ipsec_tunnels,
            pa::prisma_access::prisma_access_get_clientless_users,
            pa::prisma_access::prisma_access_get_dashboard,
            pa::prisma_access::prisma_access_get_remote_network_detail,
            // Zone Mapr commands
            zone_mapr::commands::zonemapr_initialize,
            zone_mapr::commands::zonemapr_import_data,
            zone_mapr::commands::zonemapr_is_initialized,
            zone_mapr::commands::zonemapr_lookup_ip,
            zone_mapr::commands::zonemapr_bulk_lookup,
            zone_mapr::commands::zonemapr_search_zones,
            zone_mapr::commands::zonemapr_get_zones,
            zone_mapr::commands::zonemapr_get_statistics,
            zone_mapr::commands::zonemapr_infoblox_stats,
            zone_mapr::commands::zonemapr_infoblox_browse,
            zone_mapr::commands::zonemapr_infoblox_search,
            zone_mapr::commands::zonemapr_calculate_subnet,
            zone_mapr::commands::zonemapr_endpoint_lookup,
            zone_mapr::commands::zonemapr_check_panorama_connection,
            // Tech Analyzer commands
            pa::techanalyzer_commands::techanalyzer_list_sessions,
            pa::techanalyzer_commands::techanalyzer_analyze_file,
            pa::techanalyzer_commands::techanalyzer_get_session,
            pa::techanalyzer_commands::techanalyzer_get_findings,
            pa::techanalyzer_commands::techanalyzer_delete_session,
            pa::techanalyzer_commands::techanalyzer_generate_report,
            pa::techanalyzer_commands::techanalyzer_compare_sessions,
            // GHOSTSUITE - GhostDNS commands
            ghostsuite::ghostdns::ghostdns_compare_resolvers,
            ghostsuite::ghostdns::ghostdns_quick_lookup,
            ghostsuite::ghostdns::ghostdns_reverse_lookup,
            ghostsuite::ghostdns::ghostdns_check_propagation,
            ghostsuite::ghostdns::ghostdns_get_resolvers,
            // GHOSTSUITE - GhostProbe commands
            ghostsuite::ghostprobe::ghostprobe_ping,
            ghostsuite::ghostprobe::ghostprobe_traceroute,
            ghostsuite::ghostprobe::ghostprobe_mtu_discovery,
            ghostsuite::ghostprobe::ghostprobe_port_test,
            ghostsuite::ghostprobe::ghostprobe_quick_scan,
            // GHOSTSUITE - GhostSNMP commands
            ghostsuite::ghostsnmp::ghostsnmp_get,
            ghostsuite::ghostsnmp::ghostsnmp_walk,
            ghostsuite::ghostsnmp::ghostsnmp_system_info,
            ghostsuite::ghostsnmp::ghostsnmp_poll_interfaces,
            ghostsuite::ghostsnmp::ghostsnmp_get_mib_tree,
            ghostsuite::ghostsnmp::ghostsnmp_get_well_known_oids,
            // GHOSTSUITE - GhostCalc commands
            ghostsuite::ghostcalc::ghostcalc_subnet,
            ghostsuite::ghostcalc::ghostcalc_vlsm,
            ghostsuite::ghostcalc::ghostcalc_supernet,
            ghostsuite::ghostcalc::ghostcalc_mac_info,
            ghostsuite::ghostcalc::ghostcalc_bandwidth,
            ghostsuite::ghostcalc::ghostcalc_tcp_bdp,
            // GHOSTSUITE - Layers commands
            ghostsuite::layers::layers_get_info,
            ghostsuite::layers::layers_run_tests,
            ghostsuite::layers::layers_run_single,
            // GHOSTSUITE - Surveyor commands
            ghostsuite::surveyor::surveyor_get_config,
            ghostsuite::surveyor::surveyor_save_config,
            ghostsuite::surveyor::surveyor_scan,
            ghostsuite::surveyor::surveyor_quick_scan,
            ghostsuite::surveyor::surveyor_get_results,
            ghostsuite::surveyor::surveyor_get_summary,
            ghostsuite::surveyor::surveyor_get_status,
            ghostsuite::surveyor::surveyor_clear_results,
            // GHOSTSUITE - GhostMap commands
            ghostsuite::ghostmap::ghostmap_get_profiles,
            ghostsuite::ghostmap::ghostmap_get_history,
            ghostsuite::ghostmap::ghostmap_quick_scan,
            ghostsuite::ghostmap::ghostmap_get_result,
            ghostsuite::ghostmap::ghostmap_delete_scan,
            // GHOSTSUITE - GhostPerf commands
            ghostsuite::ghostperf::ghostperf_get_default_config,
            ghostsuite::ghostperf::ghostperf_get_default_server_config,
            ghostsuite::ghostperf::ghostperf_run_test,
            ghostsuite::ghostperf::ghostperf_get_server_status,
            ghostsuite::ghostperf::ghostperf_start_server,
            ghostsuite::ghostperf::ghostperf_stop_server,
            ghostsuite::ghostperf::ghostperf_get_results,
            ghostsuite::ghostperf::ghostperf_delete_result,
            ghostsuite::ghostperf::ghostperf_get_agents,
            ghostsuite::ghostperf::ghostperf_add_agent,
            ghostsuite::ghostperf::ghostperf_delete_agent,
            ghostsuite::ghostperf::ghostperf_ping_agent,
            ghostsuite::ghostperf::ghostperf_get_baselines,
            ghostsuite::ghostperf::ghostperf_delete_baseline,
            ghostsuite::ghostperf::ghostperf_get_qos_profiles,
            // GHOSTSUITE - Explorer commands
            ghostsuite::explorer::explorer_get_home,
            ghostsuite::explorer::explorer_list_directory,
            ghostsuite::explorer::explorer_get_space_info,
            ghostsuite::explorer::explorer_create_directory,
            ghostsuite::explorer::explorer_create_file,
            ghostsuite::explorer::explorer_rename,
            ghostsuite::explorer::explorer_delete,
            // UTILITIES - RSAT Vision commands
            utilities::rsat::rsat_get_system_status,
            utilities::rsat::rsat_scan_features,
            utilities::rsat::rsat_install_feature,
            utilities::rsat::rsat_uninstall_feature,
            utilities::rsat::rsat_launch_tool,
            // UTILITIES - USB Repair commands
            utilities::usb_repair::usb_get_devices,
            utilities::usb_repair::usb_check_health,
            utilities::usb_repair::usb_repair_device,
            utilities::usb_repair::usb_run_chkdsk,
            utilities::usb_repair::usb_scan_files,
            utilities::usb_repair::usb_eject_device,
            utilities::usb_repair::usb_get_system_info,
            // UTILITIES - EV-TRACKR commands
            utilities::ev_trackr::ev_get_all_tickets,
            utilities::ev_trackr::ev_get_active_tickets,
            utilities::ev_trackr::ev_get_archived_tickets,
            utilities::ev_trackr::ev_get_ticket_by_id,
            utilities::ev_trackr::ev_create_ticket,
            utilities::ev_trackr::ev_update_ticket,
            utilities::ev_trackr::ev_update_ticket_status,
            utilities::ev_trackr::ev_delete_ticket,
            utilities::ev_trackr::ev_search_tickets,
            utilities::ev_trackr::ev_get_ticket_stats,
            utilities::ev_trackr::ev_get_ticket_updates,
            utilities::ev_trackr::ev_create_ticket_update,
            utilities::ev_trackr::ev_delete_ticket_update,
            utilities::ev_trackr::ev_get_ticket_attachments,
            utilities::ev_trackr::ev_add_attachment,
            utilities::ev_trackr::ev_delete_attachment,
            utilities::ev_trackr::ev_open_attachment,
            utilities::ev_trackr::ev_open_file,
            utilities::ev_trackr::ev_open_exports_folder,
            utilities::ev_trackr::ev_export_to_pdf,
            utilities::ev_trackr::ev_export_to_docx,
            utilities::ev_trackr::ev_export_all_to_pdf,
            utilities::ev_trackr::ev_export_all_to_docx,
            // UTILITIES - GHOSTXFER commands (File System)
            utilities::ghostxfer::list_directory,
            utilities::ghostxfer::get_file_info,
            utilities::ghostxfer::read_file_preview,
            utilities::ghostxfer::browse_folder,
            utilities::ghostxfer::get_drives,
            // GHOSTXFER - Comparison commands
            utilities::ghostxfer::compare_folders,
            utilities::ghostxfer::get_comparison_stats,
            // GHOSTXFER - Sync commands
            utilities::ghostxfer::get_sync_preview,
            utilities::ghostxfer::sync_folders,
            utilities::ghostxfer::cancel_operation,
            // GHOSTXFER - Transfer commands
            utilities::ghostxfer::connect_sftp,
            utilities::ghostxfer::connect_ftp,
            utilities::ghostxfer::gx_disconnect,
            utilities::ghostxfer::list_remote_directory,
            utilities::ghostxfer::download_file,
            utilities::ghostxfer::upload_file,
            utilities::ghostxfer::create_remote_directory,
            utilities::ghostxfer::delete_remote_file,
            utilities::ghostxfer::delete_remote_directory,
            utilities::ghostxfer::rename_remote,
            utilities::ghostxfer::get_remote_file_info,
            // GHOSTXFER - P2P Server commands
            utilities::ghostxfer::start_p2p_server,
            utilities::ghostxfer::stop_p2p_server,
            utilities::ghostxfer::get_p2p_status,
            utilities::ghostxfer::get_local_ip,
            // GHOSTXFER - History commands
            utilities::ghostxfer::get_transfer_history,
            utilities::ghostxfer::get_transfer_session,
            utilities::ghostxfer::delete_transfer_session,
            utilities::ghostxfer::clear_transfer_history,
            utilities::ghostxfer::get_session_errors,
            utilities::ghostxfer::get_quick_restart_config,
            utilities::ghostxfer::save_session,
            utilities::ghostxfer::get_saved_sessions,
            utilities::ghostxfer::delete_saved_session,
            utilities::ghostxfer::update_session_last_connected,
            utilities::ghostxfer::update_saved_session,
            // GHOSTXFER - Mirror commands
            utilities::ghostxfer::get_mirror_preview,
            utilities::ghostxfer::execute_mirror,
            utilities::ghostxfer::verify_mirror,
            utilities::ghostxfer::cancel_mirror,
            // GHOSTXFER - Config commands
            utilities::ghostxfer::init_config,
            utilities::ghostxfer::get_app_config,
            utilities::ghostxfer::save_app_config,
            utilities::ghostxfer::add_recent_local_path,
            utilities::ghostxfer::add_recent_remote_path,
            // GHOSTXFER - Utility commands
            utilities::ghostxfer::validate_local_path,
            utilities::ghostxfer::get_disk_space,
            utilities::ghostxfer::estimate_transfer_size,
            utilities::ghostxfer::preflight_check,
            // GHOSTXFER - Watch mode commands
            utilities::ghostxfer::start_watch,
            utilities::ghostxfer::stop_watch,
            utilities::ghostxfer::get_watch_status,
            utilities::ghostxfer::get_watch_events,
            // GHOSTXFER - Report commands
            utilities::ghostxfer::export_transfer_report,
            utilities::ghostxfer::save_report_to_file,
            // GHOST - SSH Terminal Manager commands
            ghost::commands::settings_commands::ghost_initialize,
            ghost::commands::settings_commands::ghost_is_initialized,
            // GHOST - Connection commands
            ghost::commands::connection_commands::ghost_get_connections,
            ghost::commands::connection_commands::ghost_get_connection,
            ghost::commands::connection_commands::ghost_save_connection,
            ghost::commands::connection_commands::ghost_delete_connection,
            ghost::commands::connection_commands::ghost_get_connection_groups,
            ghost::commands::connection_commands::ghost_save_connection_group,
            ghost::commands::connection_commands::ghost_delete_connection_group,
            ghost::commands::connection_commands::ghost_get_connection_history,
            ghost::commands::connection_commands::ghost_export_connections,
            ghost::commands::connection_commands::ghost_import_connections,
            // GHOST - SSH commands
            ghost::commands::ssh_commands::ghost_connect_ssh,
            ghost::commands::ssh_commands::ghost_connect_ssh_direct,
            ghost::commands::ssh_commands::ghost_disconnect_ssh,
            ghost::commands::ssh_commands::ghost_send_input,
            ghost::commands::ssh_commands::ghost_resize_terminal,
            ghost::commands::ssh_commands::ghost_get_active_sessions,
            ghost::commands::ssh_commands::ghost_get_session_log_path,
            ghost::commands::ssh_commands::ghost_log_input,
            // GHOST - Focus session commands (for OMNIS integration)
            ghost::commands::ssh_commands::ghost_focus_session,
            ghost::commands::ssh_commands::ghost_unfocus_session,
            ghost::commands::ssh_commands::ghost_get_focused_session,
            ghost::commands::ssh_commands::ghost_is_session_focused,
            ghost::commands::ssh_commands::ghost_execute_on_focused,
            // GHOST - Serial console commands
            ghost::commands::serial_commands::ghost_list_serial_ports,
            ghost::commands::serial_commands::ghost_get_common_baud_rates,
            ghost::commands::serial_commands::ghost_connect_serial,
            ghost::commands::serial_commands::ghost_disconnect_serial,
            ghost::commands::serial_commands::ghost_serial_send_input,
            ghost::commands::serial_commands::ghost_serial_send_raw,
            ghost::commands::serial_commands::ghost_serial_send_break,
            ghost::commands::serial_commands::ghost_serial_set_dtr,
            ghost::commands::serial_commands::ghost_serial_set_rts,
            ghost::commands::serial_commands::ghost_serial_get_modem_signals,
            ghost::commands::serial_commands::ghost_serial_set_baud_rate,
            ghost::commands::serial_commands::ghost_serial_clear_buffers,
            ghost::commands::serial_commands::ghost_get_active_serial_sessions,
            ghost::commands::serial_commands::ghost_check_serial_port_available,
            // GHOST - Settings commands
            ghost::commands::settings_commands::ghost_get_ssh_keys,
            ghost::commands::settings_commands::ghost_generate_ssh_key,
            ghost::commands::settings_commands::ghost_import_ssh_key,
            ghost::commands::settings_commands::ghost_delete_ssh_key,
            ghost::commands::settings_commands::ghost_get_snippets,
            ghost::commands::settings_commands::ghost_save_snippet,
            ghost::commands::settings_commands::ghost_delete_snippet,
            ghost::commands::settings_commands::ghost_get_app_settings,
            ghost::commands::settings_commands::ghost_save_app_settings,
            // GHOST - Session Logging commands
            ghost::commands::settings_commands::ghost_get_log_settings,
            ghost::commands::settings_commands::ghost_save_log_settings,
            ghost::commands::settings_commands::ghost_get_default_log_directory,
            ghost::commands::settings_commands::ghost_open_log_directory,
            // GHOST - Panorama Sync commands
            ghost::commands::panorama_sync::ghost_init_palo_alto_group,
            ghost::commands::panorama_sync::ghost_sync_panorama_firewalls,
            ghost::commands::panorama_sync::ghost_get_panorama_sync_status,
            ghost::commands::panorama_sync::ghost_init_default_groups,
            // Health check commands
            commands::health::health_check,
            commands::health::health_ping,
            commands::health::get_version_info,
            // EKLIPSE - Firewall Monitor commands
            eklipse::commands::eklipse_get_system_info,
            eklipse::commands::eklipse_poll_metrics,
            eklipse::commands::eklipse_get_snapshot,
            eklipse::commands::eklipse_get_current_metrics,
            eklipse::commands::eklipse_get_alerts,
            eklipse::commands::eklipse_acknowledge_alert,
            eklipse::commands::eklipse_disconnect,
            eklipse::commands::eklipse_list_sessions,
            // Eklipse SSH channel + scenario surface. These were authored and
            // compiled but never registered, so the whole SSH capability in
            // `ssh_channel.rs` was unreachable from the UI (docs/06 A5.2).
            eklipse::commands::eklipse_ssh_connect,
            eklipse::commands::eklipse_ssh_disconnect,
            eklipse::commands::eklipse_ssh_execute,
            eklipse::commands::eklipse_ssh_queue_command,
            eklipse::commands::eklipse_ssh_health,
            eklipse::commands::eklipse_ssh_set_polling,
            eklipse::commands::eklipse_ssh_set_polling_active,
            eklipse::commands::eklipse_ssh_list_devices,
            eklipse::commands::eklipse_get_session_info,
            eklipse::commands::eklipse_set_scenario,
            eklipse::commands::eklipse_highlight_output,
            eklipse::commands::eklipse_highlight_styles,
            eklipse::syntax_highlighter::highlight_panos_output,
            eklipse::syntax_highlighter::get_highlight_styles,
            eklipse::commands::eklipse_set_paused,
            eklipse::commands::eklipse_get_scenarios,
            eklipse::commands::eklipse_get_scenario_config,
            eklipse::commands::eklipse_apply_scenario,
            eklipse::commands::eklipse_get_quick_commands,
            // FIRESIGHT - Phase 4 Predictive Monitor commands
            eklipse::firesight_commands::firesight_get_firewalls,
            eklipse::firesight_commands::firesight_get_identity,
            eklipse::firesight_commands::firesight_get_snapshot,
            eklipse::firesight_commands::firesight_get_resources,
            eklipse::firesight_commands::firesight_get_resource_history,
            eklipse::firesight_commands::firesight_get_sessions,
            eklipse::firesight_commands::firesight_get_pbp,
            eklipse::firesight_commands::firesight_get_ha,
            eklipse::firesight_commands::firesight_get_alerts,
            eklipse::firesight_commands::firesight_acknowledge_alert,
            eklipse::firesight_commands::firesight_get_predictions,
            eklipse::firesight_commands::firesight_get_logs,
            eklipse::firesight_commands::firesight_get_scenarios,
            eklipse::firesight_commands::firesight_create_scenario,
            eklipse::firesight_commands::firesight_update_scenario,
            eklipse::firesight_commands::firesight_delete_scenario,
            eklipse::firesight_commands::firesight_get_loop_status,
            eklipse::firesight_commands::firesight_start_loop,
            eklipse::firesight_commands::firesight_stop_loop,
            eklipse::firesight_commands::firesight_pause_loop,
            eklipse::firesight_commands::firesight_resume_loop,
            eklipse::firesight_commands::firesight_trigger_poll,
            eklipse::firesight_commands::firesight_change_scenario,
            eklipse::firesight_commands::firesight_execute_command,
            eklipse::firesight_commands::firesight_update_config,
            eklipse::firesight_commands::firesight_get_connection_status,
            eklipse::firesight_commands::firesight_get_counters,
            // OMNNIS - Phase 5 Predictive Monitoring commands
            eklipse::omnnis::commands::omnnis_start_session,
            eklipse::omnnis::commands::omnnis_stop_session,
            eklipse::omnnis::commands::omnnis_get_session,
            eklipse::omnnis::commands::omnnis_list_sessions,
            eklipse::omnnis::commands::omnnis_switch_scenario,
            eklipse::omnnis::commands::omnnis_list_scenarios,
            eklipse::omnnis::commands::omnnis_acknowledge_warning,
            eklipse::omnnis::commands::omnnis_resolve_warning,
            eklipse::omnnis::commands::omnnis_get_warnings,
            eklipse::omnnis::commands::omnnis_get_quick_commands,
            eklipse::omnnis::commands::omnnis_exec_command,
            eklipse::omnnis::commands::omnnis_export_report,
            // EKLIPSE Export command
            eklipse::commands::eklipse_export_report,
            // EKLIPSE Session Logging commands
            eklipse::session_logger_commands::eklipse_get_session_logger_settings,
            eklipse::session_logger_commands::eklipse_save_session_logger_settings,
            eklipse::session_logger_commands::eklipse_get_default_session_log_directory,
            eklipse::session_logger_commands::eklipse_start_session_log,
            eklipse::session_logger_commands::eklipse_end_session_log,
            eklipse::session_logger_commands::eklipse_is_session_logging,
            eklipse::session_logger_commands::eklipse_get_session_log_stats,
            eklipse::session_logger_commands::eklipse_get_active_log_sessions,
            eklipse::session_logger_commands::eklipse_open_session_logs_directory,
            // OMNNIS Session Logging commands
            eklipse::omnnis::session_logger_commands::omnnis_get_session_logger_settings,
            eklipse::omnnis::session_logger_commands::omnnis_save_session_logger_settings,
            eklipse::omnnis::session_logger_commands::omnnis_get_default_session_log_directory,
            eklipse::omnnis::session_logger_commands::omnnis_start_session_log,
            eklipse::omnnis::session_logger_commands::omnnis_end_session_log,
            eklipse::omnnis::session_logger_commands::omnnis_is_session_logging,
            eklipse::omnnis::session_logger_commands::omnnis_get_session_log_stats,
            eklipse::omnnis::session_logger_commands::omnnis_get_active_log_sessions,
            eklipse::omnnis::session_logger_commands::omnnis_open_session_logs_directory,
            // Auth commands - Password/PIN hashing and verification
            commands::auth::auth_hash_password,
            commands::auth::auth_verify_password,
            commands::auth::auth_hash_pin,
            commands::auth::auth_verify_pin,
            commands::auth::auth_validate_password_strength,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
