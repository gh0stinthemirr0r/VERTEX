//! Infoblox Network Data
//!
//! This file contains network records from Infoblox IPAM.
//! Records have been cleared. Regenerate from CSV files if updates needed.

use crate::zone_mapr::types::InfobloxNetwork;

/// Static array of all Infoblox network records
pub static INFOBLOX_NETWORKS: &[InfobloxNetworkData] = &[];

/// Static network data structure (string slices for zero-copy)
#[derive(Debug, Clone, Copy)]
pub struct InfobloxNetworkData {
    pub network: &'static str,
    pub comment: &'static str,
    pub ipam_utilization: &'static str,
    pub discovered_vlan_id: &'static str,
    pub discovered_vlan_name: &'static str,
    pub assigned_vlan_id: &'static str,
    pub assigned_vlan_name: &'static str,
    pub vrf_name: &'static str,
    pub vrf_description: &'static str,
    pub vrf_rd: &'static str,
    pub bgp_as: &'static str,
}

impl InfobloxNetworkData {
    /// Convert to owned InfobloxNetwork
    pub fn to_infoblox_network(&self) -> InfobloxNetwork {
        InfobloxNetwork {
            network: self.network.to_string(),
            comment: self.comment.to_string(),
            ipam_utilization: if self.ipam_utilization.is_empty() { None } else { Some(self.ipam_utilization.to_string()) },
            discover_now: None,
            discovery_engine: None,
            discovered_vlan_id: if self.discovered_vlan_id.is_empty() { None } else { Some(self.discovered_vlan_id.to_string()) },
            discovered_vlan_name: if self.discovered_vlan_name.is_empty() { None } else { Some(self.discovered_vlan_name.to_string()) },
            assigned_vlan_id: if self.assigned_vlan_id.is_empty() { None } else { Some(self.assigned_vlan_id.to_string()) },
            assigned_vlan_name: if self.assigned_vlan_name.is_empty() { None } else { Some(self.assigned_vlan_name.to_string()) },
            vrf_name: if self.vrf_name.is_empty() { None } else { Some(self.vrf_name.to_string()) },
            vrf_description: if self.vrf_description.is_empty() { None } else { Some(self.vrf_description.to_string()) },
            vrf_rd: if self.vrf_rd.is_empty() { None } else { Some(self.vrf_rd.to_string()) },
            bgp_as: if self.bgp_as.is_empty() { None } else { Some(self.bgp_as.to_string()) },
            parsed_network: None,
        }
    }
}

/// Get the total number of networks
pub fn network_count() -> usize {
    INFOBLOX_NETWORKS.len()
}

/// Iterator over all networks
pub fn iter_networks() -> impl Iterator<Item = &'static InfobloxNetworkData> {
    INFOBLOX_NETWORKS.iter()
}
