//! Integration tests verifying every remediated VERTEX backend subsystem.

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc;

// ─── 1. Scenario Engine ──────────────────────────────────────────────────────

#[test]
fn scenario_engine_loads_all_groups_and_command_text() {
    use vertex::core::scenario::{ScenarioCommand, ScenarioEngine, ScenarioGroupId};

    let engine = ScenarioEngine::new();
    let groups = engine.get_groups();
    assert_eq!(groups.len(), ScenarioGroupId::all().len());

    let hits = engine.search_scenarios("session");
    assert!(!hits.is_empty(), "expected scenario search results for 'session'");

    let static_cmd = ScenarioCommand::static_cmd("show system info");
    assert_eq!(static_cmd.command_text(), "show system info");

    let param_cmd = ScenarioCommand::parameterized("show session id {id}", vec![]);
    assert_eq!(param_cmd.command_text(), "show session id {id}");

    let dyn_cmd = ScenarioCommand::enumerate_interfaces("show interface {item}");
    assert_eq!(dyn_cmd.command_text(), "show interface all");
}

// ─── 2. Report Engine (PDF, XLSX, HTML, DOCX, JSON, CSV) ────────────────────

#[test]
fn report_engine_generates_valid_pdf_xlsx_and_all_formats() {
    use vertex::core::findings::{Finding, FindingCategory};
    use vertex::core::scoring::HealthScore;
    use vertex::core::session::{BucketType, Severity};
    use vertex::reporting::{ReportConfig, ReportContext, ReportEngine, ReportFormat, ReportMetadata};

    let findings = vec![
        Finding::new(
            BucketType::DataplaneDeepDive,
            "show running resource-monitor",
            Severity::Critical,
            FindingCategory::ResourceExhaustion,
            "Dataplane CPU Saturation",
            "DP0 CPU utilization exceeded 95% for 5 minutes.",
        ),
        Finding::new(
            BucketType::HaStateDetail,
            "show high-availability state",
            Severity::High,
            FindingCategory::HighAvailability,
            "HA Peer Sync Lag",
            "Running configuration is out of sync.",
        ),
    ];

    let context = ReportContext {
        metadata: ReportMetadata {
            title: "VERTEX Integration Report".into(),
            firewall_host: "fw-test.local".into(),
            reference_id: "sess-test-1".into(),
            ..Default::default()
        },
        session: None,
        analysis: None,
        health_score: Some(HealthScore::calculate(&findings)),
        findings,
        insights: vec![],
        recommendations: vec![],
        system_identity: None,
        command_outputs: HashMap::new(),
        config: ReportConfig::default(),
    };

    let engine = ReportEngine::new();

    // PDF
    let pdf = engine.generate_safe(ReportFormat::Pdf, context.clone()).unwrap();
    assert!(pdf.data.starts_with(b"%PDF-"), "PDF must start with %PDF- magic");
    assert!(pdf.size_bytes > 200);

    // Excel (valid XLSX zip archive containing xl/workbook.xml)
    let xlsx = engine.generate_safe(ReportFormat::Excel, context.clone()).unwrap();
    assert!(xlsx.data.starts_with(b"PK\x03\x04"), "XLSX must be a valid ZIP archive");
    let mut archive = zip::ZipArchive::new(Cursor::new(&xlsx.data)).unwrap();
    let mut workbook_xml = String::new();
    archive.by_name("xl/workbook.xml").unwrap().read_to_string(&mut workbook_xml).unwrap();
    assert!(workbook_xml.contains("<workbook"));

    // HTML, DOCX, JSON, CSV
    for fmt in [
        ReportFormat::Html,
        ReportFormat::Docx,
        ReportFormat::Json,
        ReportFormat::Csv,
    ] {
        let out = engine.generate_safe(fmt, context.clone()).unwrap();
        assert!(out.size_bytes > 50, "{:?} output unexpectedly small", fmt);
    }
}

// ─── 3. GhostPCAP pure-Rust libpcap decoder ──────────────────────────────────

fn build_synthetic_pcap(little_endian: bool) -> Vec<u8> {
    let push_u16 = |buf: &mut Vec<u8>, v: u16, le: bool| {
        buf.extend_from_slice(&if le { v.to_le_bytes() } else { v.to_be_bytes() });
    };
    let push_u32 = |buf: &mut Vec<u8>, v: u32, le: bool| {
        buf.extend_from_slice(&if le { v.to_le_bytes() } else { v.to_be_bytes() });
    };

    let mut out = Vec::new();
    // Global header (24 bytes)
    out.extend_from_slice(if little_endian {
        &[0xd4, 0xc3, 0xb2, 0xa1]
    } else {
        &[0xa1, 0xb2, 0xc3, 0xd4]
    });
    push_u16(&mut out, 2, little_endian); // version_major
    push_u16(&mut out, 4, little_endian); // version_minor
    push_u32(&mut out, 0, little_endian); // thiszone
    push_u32(&mut out, 0, little_endian); // sigfigs
    push_u32(&mut out, 65535, little_endian); // snaplen
    push_u32(&mut out, 1, little_endian); // linktype = Ethernet

    let mut add_pkt = |ts_sec: u32, frame: Vec<u8>| {
        push_u32(&mut out, ts_sec, little_endian);
        push_u32(&mut out, 0, little_endian);
        push_u32(&mut out, frame.len() as u32, little_endian);
        push_u32(&mut out, frame.len() as u32, little_endian);
        out.extend_from_slice(&frame);
    };

    // Packet 1: Ethernet + IPv4 + TCP (10.0.0.1:50000 -> 10.0.0.2:443 SYN -> TLS)
    let mut tcp = vec![0u8; 14 + 20 + 20];
    tcp[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
    tcp[14] = 0x45; // IPv4 IHL=5
    tcp[23] = 6; // TCP
    tcp[26..30].copy_from_slice(&[10, 0, 0, 1]);
    tcp[30..34].copy_from_slice(&[10, 0, 0, 2]);
    tcp[34..36].copy_from_slice(&50000u16.to_be_bytes());
    tcp[36..38].copy_from_slice(&443u16.to_be_bytes());
    tcp[47] = 0x02; // SYN
    add_pkt(1_700_000_001, tcp);

    // Packet 2: Ethernet + IPv4 + UDP (10.0.0.1:55555 -> 8.8.8.8:53 -> DNS)
    let mut udp = vec![0u8; 14 + 20 + 8];
    udp[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
    udp[14] = 0x45;
    udp[23] = 17; // UDP
    udp[26..30].copy_from_slice(&[10, 0, 0, 1]);
    udp[30..34].copy_from_slice(&[8, 8, 8, 8]);
    udp[34..36].copy_from_slice(&55555u16.to_be_bytes());
    udp[36..38].copy_from_slice(&53u16.to_be_bytes());
    udp[38..40].copy_from_slice(&8u16.to_be_bytes());
    add_pkt(1_700_000_002, udp);

    // Packet 3: Ethernet + IPv4 + ICMP
    let mut icmp = vec![0u8; 14 + 20 + 8];
    icmp[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
    icmp[14] = 0x45;
    icmp[23] = 1; // ICMP
    icmp[26..30].copy_from_slice(&[10, 0, 0, 5]);
    icmp[30..34].copy_from_slice(&[10, 0, 0, 6]);
    icmp[34] = 8; // Echo Request
    add_pkt(1_700_000_003, icmp);

    // Packet 4: Ethernet + ARP
    let mut arp = vec![0u8; 14 + 28];
    arp[12..14].copy_from_slice(&0x0806u16.to_be_bytes());
    arp[20..22].copy_from_slice(&1u16.to_be_bytes()); // Request
    arp[28..32].copy_from_slice(&[10, 0, 0, 1]);
    arp[38..42].copy_from_slice(&[10, 0, 0, 254]);
    add_pkt(1_700_000_004, arp);

    out
}

#[test]
fn ghostpcap_decodes_le_be_and_rejects_invalid_headers() {
    use vertex::ghostsuite::ghostpcap::parse_pcap_bytes;

    for le in [true, false] {
        let data = build_synthetic_pcap(le);
        let (linktype, pkts) = parse_pcap_bytes(&data).unwrap();
        assert_eq!(linktype, 1);
        assert_eq!(pkts.len(), 4);

        assert_eq!(pkts[0].protocol, "TLS");
        assert_eq!(pkts[0].src_ip, "10.0.0.1");
        assert_eq!(pkts[0].dst_ip, "10.0.0.2");
        assert_eq!(pkts[0].src_port, Some(50000));
        assert_eq!(pkts[0].dst_port, Some(443));
        assert!(pkts[0].info.contains("SYN"));

        assert_eq!(pkts[1].protocol, "DNS");
        assert_eq!(pkts[1].dst_ip, "8.8.8.8");
        assert_eq!(pkts[1].dst_port, Some(53));

        assert_eq!(pkts[2].protocol, "ICMP");
        assert_eq!(pkts[3].protocol, "ARP");
        assert_eq!(pkts[3].dst_ip, "10.0.0.254");
    }

    assert!(parse_pcap_bytes(b"short").is_err());
    assert!(parse_pcap_bytes(&vec![0u8; 32]).is_err());
}

// ─── 4. GhostProbe banner grab & ping ────────────────────────────────────────

#[tokio::test]
async fn ghostprobe_port_test_captures_real_banner_and_closed_port() {
    use vertex::ghostsuite::ghostprobe::ghostprobe_port_test;
    use vertex::ghostsuite::types::PortStatus;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let open_port = listener.local_addr().unwrap().port();

    // Reserve and drop a port so we know a closed port.
    let closed_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let closed_port = closed_listener.local_addr().unwrap().port();
    drop(closed_listener);

    let srv = tokio::spawn(async move {
        if let Ok((mut s, _)) = listener.accept().await {
            let _ = s.write_all(b"SSH-2.0-VertexTest\r\n").await;
            let _ = s.flush().await;
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    });

    let res = ghostprobe_port_test(
        "127.0.0.1".into(),
        vec![open_port, closed_port],
        Some(4000),
        Some(true),
    )
    .await
    .unwrap();

    assert_eq!(res.probes.len(), 2);
    assert_eq!(res.probes[0].status, PortStatus::Open);
    assert_eq!(res.probes[0].banner.as_deref(), Some("SSH-2.0-VertexTest"));
    // Windows loopback RST retry can occasionally exceed connect timeout and report Filtered.
    assert!(
        matches!(res.probes[1].status, PortStatus::Closed | PortStatus::Filtered),
        "expected Closed or Filtered, got {:?}",
        res.probes[1].status
    );
    srv.abort();
}

#[tokio::test]
async fn ghostprobe_ping_loopback_succeeds() {
    use vertex::ghostsuite::ghostprobe::ghostprobe_ping;

    let res = ghostprobe_ping("127.0.0.1".into(), Some(1), Some(2000)).await.unwrap();
    assert_eq!(res.resolved_ip, "127.0.0.1");
    assert!(res.loss.sent >= 1);
}

// ─── 5. Layers custom target parameterization ────────────────────────────────

#[tokio::test]
async fn layers_run_tests_uses_custom_target_and_port() {
    use vertex::ghostsuite::layers::{layers_run_tests, LayersTestConfig, LayersTestStatus};

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();

    let srv = tokio::spawn(async move {
        for _ in 0..8 {
            if let Ok((_s, _)) = listener.accept().await {}
        }
    });

    let out = layers_run_tests(LayersTestConfig {
        layers: vec![1, 2, 3, 4, 5, 6],
        target: Some("127.0.0.1".into()),
        port: Some(port),
    })
    .await
    .unwrap();

    assert_eq!(out.results.len(), 6);
    for r in &out.results {
        assert!(
            matches!(r.status, LayersTestStatus::Passed),
            "Layer {} ({}) failed: {}",
            r.layer,
            r.name,
            r.message
        );
    }
    assert_eq!(out.summary.passed, 6);
    srv.abort();
}

// ─── 6. GhostCert cipher analysis ────────────────────────────────────────────

#[test]
fn ghostcert_cipher_analyzer_classifies_strong_and_weak_suites() {
    use vertex::ghostsuite::ghostcert::analyze_cipher_suite_name;

    let strong = analyze_cipher_suite_name("TLS_AES_256_GCM_SHA384");
    assert_eq!(strong["protocol"], "TLS 1.3");
    assert_eq!(strong["strength"], "Strong");
    assert_eq!(strong["is_secure"], true);

    let tls12 = analyze_cipher_suite_name("ECDHE-RSA-AES256-GCM-SHA384");
    assert_eq!(tls12["protocol"], "TLS 1.2");
    assert_eq!(tls12["key_exchange"], "ECDHE");
    assert_eq!(tls12["is_secure"], true);

    let weak_rc4 = analyze_cipher_suite_name("RC4-MD5");
    assert_eq!(weak_rc4["is_secure"], false);
    assert_eq!(weak_rc4["strength"], "Weak");
    assert!(!weak_rc4["weaknesses"].as_array().unwrap().is_empty());

    let weak_3des = analyze_cipher_suite_name("DES-CBC3-SHA");
    assert_eq!(weak_3des["is_secure"], false);
    assert!(!weak_3des["weaknesses"].as_array().unwrap().is_empty());
}

// ─── 7. GhostVault AES-256-GCM crypto round-trip ─────────────────────────────

#[test]
fn ghostvault_crypto_encrypts_decrypts_and_rejects_wrong_password() {
    use vertex::ghost::crypto::GhostVault;

    let vault = GhostVault::new("correct-horse-battery-staple").unwrap();
    let ct = vault.encrypt("super-secret-api-key").unwrap();
    assert_ne!(ct, "super-secret-api-key");
    assert_eq!(vault.decrypt(&ct).unwrap(), "super-secret-api-key");

    let wrong = GhostVault::new("wrong-password").unwrap();
    assert!(wrong.decrypt(&ct).is_err());
}

// ─── 8. Timewarp Engine ──────────────────────────────────────────────────────

#[test]
fn timewarp_snapshot_compare_drift_rollback_and_export() {
    use vertex::pa::timewarp::{
        export_snapshot_json, ConfigData, GlobalSettingsSnapshot, ObjectsSnapshot,
        RollbackStrategy, RuleSnapshot, RuleType, RulebaseType, SnapshotMetadata, SnapshotTrigger,
        SnapshotType, TimewarpEngine,
    };

    let empty_cfg = |rules: Vec<RuleSnapshot>| ConfigData {
        device_groups: vec![],
        rules,
        objects: ObjectsSnapshot {
            address_objects: vec![],
            address_groups: vec![],
            service_objects: vec![],
            service_groups: vec![],
            application_groups: vec![],
            application_filters: vec![],
            tags: vec![],
            regions: vec![],
            dynamic_user_groups: vec![],
            external_dynamic_lists: vec![],
            schedules: vec![],
            security_profile_groups: vec![],
        },
        routing: None,
        templates: vec![],
        zones: vec![],
        interfaces: vec![],
        nat_rules: vec![],
        qos_policies: vec![],
        decryption_rules: vec![],
        authentication_policies: vec![],
        log_forwarding: vec![],
        global_settings: GlobalSettingsSnapshot::default(),
    };

    let meta = || SnapshotMetadata {
        created_by: Some("tester".into()),
        commit_id: None,
        change_description: Some("test snapshot".into()),
        labels: vec![],
        custom_fields: HashMap::new(),
        compressed: false,
        compression_algorithm: None,
        original_size_bytes: 0,
        compressed_size_bytes: None,
        encryption: None,
        retention_policy: None,
        expires_at: None,
        locked: false,
        lock_reason: None,
    };

    let rule_v1 = RuleSnapshot {
        uuid: "r-1".into(),
        name: "Allow-Web".into(),
        position: 1,
        device_group: "shared".into(),
        rulebase: RulebaseType::Pre,
        rule_type: RuleType::Security,
        action: "allow".into(),
        source_zones: vec!["trust".into()],
        destination_zones: vec!["untrust".into()],
        source_addresses: vec!["any".into()],
        destination_addresses: vec!["any".into()],
        source_users: vec!["any".into()],
        source_hip_profiles: vec!["any".into()],
        services: vec!["application-default".into()],
        applications: vec!["ssl".into()],
        categories: vec!["any".into()],
        disabled: false,
        description: None,
        tags: vec![],
        log_start: false,
        log_end: true,
        log_setting: None,
        profile_setting: None,
        negate_source: false,
        negate_destination: false,
        schedule: None,
        target: None,
        last_modified: None,
        last_hit_timestamp: None,
        hit_count: None,
    };

    let engine = TimewarpEngine::new();
    let s1 = engine
        .create_snapshot(
            "conn-1",
            empty_cfg(vec![rule_v1.clone()]),
            None,
            SnapshotType::Manual,
            SnapshotTrigger::UserInitiated {
                user_id: "tester".into(),
                reason: None,
            },
            meta(),
            None,
        )
        .unwrap();

    let mut rule_v2 = rule_v1.clone();
    rule_v2.action = "deny".into();
    let s2 = engine
        .create_snapshot(
            "conn-1",
            empty_cfg(vec![rule_v2]),
            None,
            SnapshotType::Manual,
            SnapshotTrigger::UserInitiated {
                user_id: "tester".into(),
                reason: None,
            },
            meta(),
            Some(s1.id.clone()),
        )
        .unwrap();

    let diff = engine.compare_snapshots(&s1, &s2).unwrap();
    assert!(diff.summary.total_changes >= 1);

    let drift = engine.detect_drift(&s1, &s2).unwrap();
    assert!(!drift.drifts.is_empty());

    let plan = engine
        .generate_rollback_plan(&s1, &s2, RollbackStrategy::Full, "tester")
        .unwrap();
    assert!(!plan.id.is_empty());

    let exported = export_snapshot_json(&s1).unwrap();
    assert!(exported.contains("Allow-Web"));
}

// ─── 9. SessionManager event forwarding ──────────────────────────────────────

#[tokio::test]
async fn session_manager_emits_bucket_finding_health_and_cancel_events() {
    use vertex::core::findings::{Finding, FindingCategory};
    use vertex::core::scoring::HealthScore;
    use vertex::core::session::{BucketType, SessionEvent, SessionManager, Severity};
    use vertex::ssh::{AuthMethod, ConnectionConfig, SecureString};

    let mgr = SessionManager::new();
    let (tx, mut rx) = mpsc::channel(32);
    let cfg = ConnectionConfig {
        host: "127.0.0.1".into(),
        port: 22,
        username: "admin".into(),
        auth_method: AuthMethod::Password {
            password: SecureString::new("pw"),
        },
        connection_timeout_secs: 5,
        command_timeout_secs: 5,
        max_retries: 1,
        retry_delay_ms: 100,
        keepalive_interval_secs: 30,
    };

    let session = mgr.create_session(cfg, tx);
    session.start_bucket(BucketType::FastLoop).await;
    session.add_finding(Finding::new(
        BucketType::FastLoop,
        "show counter global",
        Severity::High,
        FindingCategory::PerformanceDegradation,
        "Packet Drops",
        "Detected drops",
    ));
    session.complete_bucket(BucketType::FastLoop, 1).await;
    session
        .update_health_score(HealthScore::calculate(&session.get_findings()))
        .await;
    let _ = session.cancel().await;

    let mut saw_bucket_started = false;
    let mut saw_bucket_completed = false;
    let mut saw_finding = false;
    let mut saw_health = false;

    for _ in 0..10 {
        match tokio::time::timeout(Duration::from_millis(500), rx.recv()).await {
            Ok(Some(ev)) => match ev {
                SessionEvent::BucketStarted { .. } => saw_bucket_started = true,
                SessionEvent::BucketCompleted { .. } => saw_bucket_completed = true,
                SessionEvent::FindingDetected { .. } => saw_finding = true,
                SessionEvent::HealthScoreUpdated { .. } => saw_health = true,
                _ => {}
            },
            _ => break,
        }
    }

    assert!(saw_bucket_started, "expected BucketStarted event");
    assert!(saw_bucket_completed, "expected BucketCompleted event");
    assert!(saw_finding, "expected FindingDetected event");
    assert!(saw_health, "expected HealthScoreUpdated event");
}

// ─── 10. Omnnis API Poller (live local HTTP mock PAN-OS XML server) ─────────

#[tokio::test]
async fn omnnis_api_poller_executes_real_http_xml_poll() {
    use vertex::eklipse::omnnis::api_poller::{ApiEndpointConfig, ApiPollerEngine};
    use vertex::eklipse::omnnis::types::{
        ApiPollConfig, MetricCategory, MetricValue, PollPriority, RetryPolicy,
    };

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();

    let server = tokio::spawn(async move {
        let mut buf = [0u8; 2048];
        if let Ok((mut s, _)) = listener.accept().await {
            let _ = s.read(&mut buf).await;
            let body = "<response status=\"success\"><result><num-active>42</num-active></result></response>";
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = s.write_all(resp.as_bytes()).await;
            let _ = s.flush().await;
        }
    });

    let cfg = ApiPollConfig {
        name: "session_active".into(),
        category: MetricCategory::Session,
        xml_cmd: "<show><session><info></info></session></show>".into(),
        interval_ms: 100,
        timeout_ms: 2000,
        enabled: true,
        priority: PollPriority::Realtime,
        retry_policy: RetryPolicy::default(),
    };
    let ep = ApiEndpointConfig {
        base_url: format!("http://127.0.0.1:{}", port),
        api_key: "test-key".into(),
        verify_ssl: false,
    };

    let poller = ApiPollerEngine::with_endpoint(vec![cfg], ep);
    let mut rx = poller.subscribe();
    poller.start().await;

    let snap = tokio::time::timeout(Duration::from_secs(3), rx.recv())
        .await
        .unwrap()
        .unwrap();
    poller.stop().await;
    server.abort();

    assert_eq!(snap.name, "session_active");
    match snap.value {
        MetricValue::Number(n) => assert!((n - 42.0).abs() < 0.001, "expected 42.0, got {}", n),
        other => panic!("expected MetricValue::Number(42.0), got {:?}", other),
    }
}

// ─── 11. Firesight Loop lifecycle ────────────────────────────────────────────

#[tokio::test]
async fn firesight_loop_engine_lifecycle_events() {
    use vertex::eklipse::firesight_loop::{
        FiresightLoopConfig, FiresightLoopEngine, LoopControlCommand, LoopEvent,
    };
    use vertex::eklipse::firesight_types::BuiltinScenario;

    let mut engine = FiresightLoopEngine::new(
        "fw-test",
        FiresightLoopConfig {
            fast_interval_secs: 60,
            medium_interval_secs: 120,
            slow_interval_secs: 300,
            log_poll_interval_secs: 60,
            ..Default::default()
        },
    );
    let tx = engine.control_sender();
    let mut rx = engine.subscribe();

    let handle = tokio::spawn(async move {
        engine.run().await;
    });

    tx.send(LoopControlCommand::Pause).await.unwrap();
    tx.send(LoopControlCommand::Resume).await.unwrap();
    tx.send(LoopControlCommand::ChangeScenario(BuiltinScenario::GeneralHealth))
        .await
        .unwrap();
    tx.send(LoopControlCommand::Stop).await.unwrap();

    let mut saw_started = false;
    let mut saw_paused = false;
    let mut saw_resumed = false;
    let mut saw_stopped = false;

    while let Ok(Ok(ev)) = tokio::time::timeout(Duration::from_secs(1), rx.recv()).await {
        match ev {
            LoopEvent::Started { .. } => saw_started = true,
            LoopEvent::Paused { .. } => saw_paused = true,
            LoopEvent::Resumed { .. } => saw_resumed = true,
            LoopEvent::Stopped { .. } => {
                saw_stopped = true;
                break;
            }
            _ => {}
        }
    }

    let _ = handle.await;
    assert!(saw_started && saw_paused && saw_resumed && saw_stopped);
}

// ─── 12. All 8 peripheral databases run real migrations ─────────────────────

#[tokio::test]
async fn peripheral_databases_run_real_migrations_and_pass_health_check() {
    use vertex::database::{
        analysis::AnalysisDatabase, automation::AutomationDatabase,
        catalyst_cntrl::CatalystCntrlDatabase, cisco_cntrl::CiscoCntrlDatabase,
        infrastructure::InfrastructureDatabase, mist_cntrl::MistCntrlDatabase,
        monitoring::MonitoringDatabase, pa_cntrl::PaCntrlDatabase,
    };

    let tmp_dir = std::env::temp_dir().join(format!("vertex_db_test_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let dir: PathBuf = tmp_dir.clone();

    let pa = PaCntrlDatabase::new(&dir).await.unwrap();
    let cisco = CiscoCntrlDatabase::new(&dir).await.unwrap();
    let mist = MistCntrlDatabase::new(&dir).await.unwrap();
    let cat = CatalystCntrlDatabase::new(&dir).await.unwrap();
    let an = AnalysisDatabase::new(&dir).await.unwrap();
    let auto = AutomationDatabase::new(&dir).await.unwrap();
    let mon = MonitoringDatabase::new(&dir).await.unwrap();
    let infra = InfrastructureDatabase::new(&dir).await.unwrap();

    for (name, pool) in [
        ("pa_cntrl", pa.pool()),
        ("cisco_cntrl", cisco.pool()),
        ("mist_cntrl", mist.pool()),
        ("catalyst_cntrl", cat.pool()),
        ("analysis", an.pool()),
        ("automation", auto.pool()),
        ("monitoring", mon.pool()),
        ("infrastructure", infra.pool()),
    ] {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM schema_migrations")
            .fetch_one(pool)
            .await
            .unwrap();
        assert_eq!(count, 1, "{} should have recorded migration v1", name);
    }

    assert!(pa.health_check().await.is_ok());
    assert!(cisco.health_check().await.is_ok());
    assert!(mist.health_check().await.is_ok());
    assert!(cat.health_check().await.is_ok());
    assert!(an.health_check().await.is_ok());
    assert!(auto.health_check().await.is_ok());
    assert!(mon.health_check().await.is_ok());
    assert!(infra.health_check().await.is_ok());

    drop((pa, cisco, mist, cat, an, auto, mon, infra));
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

// ─── 13. GhostXfer save_report_to_file & compare_folders ─────────────────────

#[tokio::test]
async fn ghostxfer_save_report_and_compare_folders() {
    use vertex::utilities::ghostxfer::commands::{compare_folders, save_report_to_file};

    let base = std::env::temp_dir().join(format!("vertex_gx_test_{}", uuid::Uuid::new_v4()));
    let left = base.join("left");
    let right = base.join("right");
    std::fs::create_dir_all(&left).unwrap();
    std::fs::create_dir_all(&right).unwrap();

    std::fs::write(left.join("same.txt"), "hello").unwrap();
    std::fs::write(right.join("same.txt"), "hello").unwrap();
    std::fs::write(left.join("diff.txt"), "aaa").unwrap();
    std::fs::write(right.join("diff.txt"), "bbb").unwrap();
    std::fs::write(left.join("only_left.txt"), "1").unwrap();
    std::fs::write(right.join("only_right.txt"), "2").unwrap();

    let cmp = compare_folders(
        left.to_string_lossy().into_owned(),
        right.to_string_lossy().into_owned(),
        true,
        None,
        None,
    )
    .await
    .unwrap();
    assert_eq!(cmp.stats.identical, 1);
    assert_eq!(cmp.stats.different, 1);
    assert_eq!(cmp.stats.left_only, 1);
    assert_eq!(cmp.stats.right_only, 1);

    let report_path = base.join("out.txt");
    let saved = save_report_to_file(
        "report-body".into(),
        Some(report_path.to_string_lossy().into_owned()),
        None,
    )
    .await
    .unwrap();
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "report-body");

    let bare_name = format!("vertex_tmp_report_{}.txt", uuid::Uuid::new_v4());
    let saved_bare = save_report_to_file("bare-body".into(), None, Some(bare_name))
        .await
        .unwrap();
    assert_eq!(std::fs::read_to_string(&saved_bare).unwrap(), "bare-body");
    let _ = std::fs::remove_file(&saved_bare);

    let _ = std::fs::remove_dir_all(&base);
}
