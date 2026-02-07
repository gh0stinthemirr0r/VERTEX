import { describe, it, expect, vi, beforeEach } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import {
  ghostlog,
  ghostipam,
  ghostcert,
  ghostwake,
  vault,
  ghostapi,
  ghostcalc,
  ghostauto,
} from '$lib/api/ghostsuite';

const mockInvoke = vi.mocked(invoke);

describe('ghostsuite API IPC contracts', () => {
  beforeEach(() => {
    mockInvoke.mockReset();
    mockInvoke.mockResolvedValue({});
  });

  it('ghostlog flattens addInput and addAlertRule with camelCase keys', async () => {
    await ghostlog.addInput({
      id: '1',
      name: 'Syslog UDP',
      input_type: 'Syslog',
      bind_address: '0.0.0.0',
      port: 514,
      protocol: 'Udp',
      tags: [],
      enabled: true,
    });
    expect(mockInvoke).toHaveBeenCalledWith('ghostlog_add_input', {
      name: 'Syslog UDP',
      inputType: 'Syslog',
      address: '0.0.0.0',
      port: 514,
    });

    await ghostlog.addAlertRule({
      id: 'r1',
      name: 'Critical Drop',
      description: null,
      condition: { pattern: 'DROP' },
      throttle_minutes: 5,
      enabled: true,
      created_at: '',
      last_triggered: null,
      trigger_count: 0,
    });
    expect(mockInvoke).toHaveBeenCalledWith('ghostlog_add_alert_rule', {
      name: 'Critical Drop',
      pattern: 'DROP',
      severity: 'warning',
    });

    await ghostlog.getAlertEvents(50);
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostlog_get_alert_events', {});
    await ghostlog.getPatterns(20);
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostlog_get_patterns', {});
  });

  it('ghostipam flattens all create commands and calls list commands', async () => {
    await ghostipam.createSubnet({ network: '10.10.0.0/24', name: 'Corp', description: 'LAN' });
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostipam_create_subnet', {
      name: 'Corp',
      cidr: '10.10.0.0/24',
      vlanId: null,
      locationId: null,
      description: 'LAN',
    });

    await ghostipam.createVlan({ vid: 100, name: 'Users', description: 'User VLAN' });
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostipam_create_vlan', {
      vlanId: 100,
      name: 'Users',
      description: 'User VLAN',
      locationId: null,
    });

    await ghostipam.createDevice({ name: 'fw-01', hostname: 'fw-01.lab', device_type: 'firewall' as never, primary_ip4: '10.0.0.1' });
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostipam_create_device', {
      name: 'fw-01',
      hostname: 'fw-01.lab',
      deviceType: 'firewall',
      ipAddress: '10.0.0.1',
      locationId: null,
      rackId: null,
      description: null,
    });

    await ghostipam.createRack({ name: 'R1', location_id: 'loc-1', height: 42 });
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostipam_create_rack', {
      name: 'R1',
      locationId: 'loc-1',
      units: 42,
      description: null,
    });

    await ghostipam.createLocation({ name: 'HQ', description: 'Primary DC' });
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostipam_create_location', {
      name: 'HQ',
      parentId: null,
      address: null,
      description: 'Primary DC',
    });

    await ghostipam.listSubnets();
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostipam_list_subnets', {});
  });

  it('ghostcert sends pemData and hostname with camelCase keys', async () => {
    await ghostcert.parseCertificate('-----BEGIN CERTIFICATE-----');
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostcert_parse_certificate', {
      pemData: '-----BEGIN CERTIFICATE-----',
    });

    await ghostcert.importCertificate('-----BEGIN CERTIFICATE-----', 'fw.example.com');
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostcert_import_certificate', {
      hostname: 'fw.example.com',
      pemData: '-----BEGIN CERTIFICATE-----',
    });

    await ghostcert.analyzeCipher('TLS_AES_256_GCM_SHA384');
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostcert_analyze_cipher', {
      hostname: 'TLS_AES_256_GCM_SHA384',
    });
  });

  it('ghostwake flattens device/group mutations and sends id for wakeDevice', async () => {
    const dev = {
      id: 'd1',
      name: 'NAS',
      hostname: null,
      mac_address: 'AA:BB:CC:DD:EE:FF',
      ip_address: '10.0.0.5',
      broadcast_address: '10.0.0.255',
      port: 9,
      secure_on_password: null,
      group_id: 'g1',
      location: null,
      description: null,
      tags: [],
      last_wake_attempt: null,
      last_online: null,
      is_online: false,
      created_at: '',
      updated_at: '',
    };

    await ghostwake.addDevice(dev as never);
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostwake_add_device', {
      name: 'NAS',
      mac: 'AA:BB:CC:DD:EE:FF',
      ip: '10.0.0.255',
      port: 9,
      groupId: 'g1',
    });

    await ghostwake.wakeDevice('d1');
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostwake_wake_device', { id: 'd1' });

    await ghostwake.addGroup({
      id: 'g1',
      name: 'Servers',
      description: 'Lab',
      wake_order: 'Parallel',
      delay_between_ms: 100,
      created_at: '',
    });
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostwake_add_group', {
      name: 'Servers',
      description: 'Lab',
    });
  });

  it('vault flattens addSecret from VaultSecretResponse', async () => {
    await vault.addSecret({
      entry: {
        id: '',
        name: 'Panorama Key',
        secret_type: 'api_token',
        url: 'https://panorama.example.com',
        username: 'admin',
        notes: 'ro',
        favorite: false,
        created_at: 0,
        modified_at: 0,
        updated_at: 0,
        access_count: 0,
        accessed_at: null,
      },
      value: 's3cr3t',
    });
    expect(mockInvoke).toHaveBeenCalledWith('vault_add_secret', {
      name: 'Panorama Key',
      secretType: 'api_token',
      value: 's3cr3t',
      url: 'https://panorama.example.com',
      username: 'admin',
      notes: 'ro',
    });
  });

  it('ghostapi uses environmentId, flattened executeRequest, and unwraps generateCode', async () => {
    await ghostapi.setActiveEnvironment('env-1');
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostapi_set_active_environment', {
      environmentId: 'env-1',
    });

    mockInvoke.mockResolvedValueOnce({ language: 'curl', code: "curl -X GET 'https://example.com'" });
    const code = await ghostapi.generateCode(
      {
        id: '1',
        name: 'Test',
        method: 'Get',
        url: 'https://example.com',
        params: [],
        query_params: [{ key: 'a', value: '1', enabled: true }],
        headers: [{ key: 'Accept', value: 'application/json', enabled: true }],
        body: null,
        auth: null,
      } as never,
      'curl'
    );
    expect(code).toBe("curl -X GET 'https://example.com'");
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostapi_generate_code', {
      method: 'GET',
      url: 'https://example.com?a=1',
      headers: [{ key: 'Accept', value: 'application/json', enabled: true }],
      body: null,
      language: 'curl',
    });
  });

  it('ghostcalc sends combined CIDR and ghostauto calls testDeviceConnection', async () => {
    await ghostcalc.calculateSubnet('192.168.1.0', 24);
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostcalc_subnet', { network: '192.168.1.0/24' });

    await ghostauto.testDeviceConnection('dev-1');
    expect(mockInvoke).toHaveBeenLastCalledWith('ghostauto_test_device_connection', {
      deviceId: 'dev-1',
    });
  });
});
