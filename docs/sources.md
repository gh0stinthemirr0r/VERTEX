# Where it comes from

What VERTEX knows about PAN-OS comes from public pages. They are listed here so that you can check them, and look again
when a new version is out. *Read* means that the page was opened, some long ones only in the part that mattered.
*Found* means that it was only seen among the results of a search. All of this was in December 2026.

What none of them settles is under
[What was never tried on a real device](how-it-decides.md#what-was-never-tried-on-a-real-device).

## The API

| Page | |
|---|---|
| [Request types and actions](https://docs.paloaltonetworks.com/ngfw/api/pan-os-xml-api-request-types-and-actions) | found |
| [Export files](https://docs.paloaltonetworks.com/ngfw/api/pan-os-xml-api-request-types-and-actions/export-files-api) | found |
| [The guide as a PDF](https://docs.paloaltonetworks.com/content/dam/techdocs/en_US/pdf/ngfw/ngfw-api.pdf) | read |
| [The XML API on pan.dev](https://pan.dev/panos/docs/xmlapi/) | read |
| [Several changes at once, in pango; no page of the documentation was found](https://github.com/PaloAltoNetworks/pango/blob/main/xmlapi/multiconfig.go) | read |
| [Names of exports, in the Ansible collection](https://paloaltonetworks.github.io/pan-os-ansible/modules/panos_export_module.html) | found |
| [Tags have to exist before they are used](https://docs.paloaltonetworks.com/pan-os/11-1/pan-os-panorama-api/get-started-with-the-pan-os-rest-api/work-with-policy-rules-on-panorama-rest-api) | found |

## Rules

| Page | |
|---|---|
| [`application-default` and the secure port](https://docs.paloaltonetworks.com/ngfw/administration/app-id/application-default) | read |
| [What a security rule is made of](https://docs.paloaltonetworks.com/ngfw/help/11-1/policies/policies-security/building-blocks-in-a-security-policy-rule) | found |
| [Forwarding rules that watch an address](https://docs.paloaltonetworks.com/pan-os/11-1/pan-os-admin/policy/policy-based-forwarding/pbf/path-monitoring-for-pbf) | read |
| [Forwarding rules, in pango](https://github.com/PaloAltoNetworks/pango/blob/v0.10.2/poli/pbf/entry.go) | read |
| [NAT rules, in pango](https://github.com/PaloAltoNetworks/pango/blob/v0.10.2/poli/nat/entry.go) | read |
| [How often rules match](https://docs.paloaltonetworks.com/pan-os/11-1/pan-os-admin/monitoring/view-policy-rule-usage) | read |
| [The counters of rules by API](https://pan.dev/panos/docs/tutorials/rule-hit-counts/) | read |
| [What a pair of firewalls keeps in step](https://docs.paloaltonetworks.com/ngfw/administration/high-availability/reference-ha-synchronization) | read |
| [Which definition of an inherited object counts](https://docs.paloaltonetworks.com/panorama/administration/manage-firewalls/manage-device-groups/manage-precedence-of-inherited-objects) | found |

## Tunnels and routing

| Page | |
|---|---|
| [Profiles for IKE](https://docs.paloaltonetworks.com/network-security/ipsec-vpn/administration/set-up-site-to-site-vpn/define-cryptographic-profiles/define-ike-crypto-profiles) | read |
| [Profiles for IPsec](https://docs.paloaltonetworks.com/network-security/ipsec-vpn/administration/set-up-site-to-site-vpn/define-cryptographic-profiles/define-ipsec-crypto-profiles) | read |
| [What goes with AES-GCM](https://docs.paloaltonetworks.com/ngfw/help/12-2/network/network-network-profiles/network-network-profiles-ike-crypto) | read |
| [Ports used for IPsec](https://docs.paloaltonetworks.com/ngfw/administration/firewall-administration/reference-port-number-usage/ports-used-for-ipsec) | found |
| [The advanced routing engine, in the upgrade tools](https://github.com/PaloAltoNetworks/pan-os-upgrade-assurance/blob/main/panos_upgrade_assurance/firewall_proxy.py) | read |
| [OSPF on the advanced routing engine](https://docs.paloaltonetworks.com/ngfw/networking/advanced-routing/configure-ospfv2-on-an-advanced-routing-engine) | found |

## Panorama

| Page | |
|---|---|
| [What became of a push, in pango](https://github.com/PaloAltoNetworks/pango/blob/main/client.go) | read |
| [What became of a push, in the Python library](https://github.com/PaloAltoNetworks/pan-os-python/blob/develop/panos/base.py) | read |
| [Sending policy to device groups](https://docs.paloaltonetworks.com/ngfw/api/pan-os-xml-api-request-types-and-actions/commit-all) | found |
| [Logs by API](https://docs.paloaltonetworks.com/ngfw/api/pan-os-xml-api-request-types-and-actions/retrieve-logs) | found |
| [Logs through Panorama, in pan-python](https://github.com/kevinsteves/pan-python/blob/master/lib/pan/xapi.py) | read |

## Operation

| Page | |
|---|---|
| [End of life of PAN-OS versions](https://www.paloaltonetworks.com/services/support/end-of-life-announcements/end-of-life-summary) | read |
| [The host key of a firewall](https://docs.paloaltonetworks.com/ngfw/pan-os-cli-quick-start/get-started-with-the-cli/verify-ssh-connection-to-firewall) | found |
| [Files with `scp`](https://docs.paloaltonetworks.com/ngfw/pan-os-cli-quick-start/use-the-cli/use-secure-copy-to-import-and-export-files) | read |
| [Captures and hardware offload](https://docs.paloaltonetworks.com/pan-os/11-1/pan-os-admin/monitoring/take-packet-captures/disable-hardware-offload) | read |
| [Knowledge base, article ClTJ](https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClTJ) | read |
| [Knowledge base, article ClfW](https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClfW) | read |
| [Commands of PAN-OS 11.1 on two pages, by BOLL](https://blog.boll.ch/wp-content/uploads/2025/01/CheatSheet-PANOS-11.1-v1.2.pdf) | read |
