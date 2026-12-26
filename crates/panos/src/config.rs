//! Fetching a configuration as the device enforces it.

use crate::client::Client;
use crate::error::{Error, Result};
use vertex_xml::{Doc, NodeRef};

/// The running configuration as one document. On a firewall that Panorama
/// manages, templates are merged in and the pushed policy is added where a
/// merged export would have it.
pub async fn running(client: &Client) -> Result<String> {
    // Panorama and older releases only know the plain form.
    let mut reply = client.op("<show><config><effective-running-config/></config></show>").await;
    if matches!(&reply, Err(Error::Device { .. }))
        || reply.as_ref().is_ok_and(|r| config_of(r.doc()).is_err())
    {
        reply = client.op("<show><config><running/></config></show>").await;
    }
    let reply = reply?;
    let config = config_of(reply.doc())?;
    let own_panorama = config.child("panorama").is_some();
    let is_panorama = config.at("devices/entry/device-group").is_some();
    if own_panorama || is_panorama {
        return Ok(config.to_xml());
    }
    // An unmanaged firewall answers with an error or with nothing.
    let pushed =
        client.op("<show><config><pushed-shared-policy></pushed-shared-policy></config></show>").await;
    let pushed = match pushed {
        Ok(reply) => reply,
        Err(Error::Device { .. } | Error::Forbidden(_)) => return Ok(config.to_xml()),
        Err(e) => return Err(e),
    };
    Ok(merge(config, pushed.result()))
}

fn config_of(doc: &Doc) -> Result<NodeRef<'_>> {
    let found = doc.root().descend().find(|n| n.tag() == "config");
    found.ok_or_else(|| Error::Malformed("the answer contains no configuration".into()))
}

fn merge(config: NodeRef<'_>, pushed: NodeRef<'_>) -> String {
    let own = config.to_xml();
    let policy = pushed.descend().find(|n| n.tag() == "panorama").map(|n| n.inner_xml()).or_else(|| {
        let bare = pushed
            .descend()
            .find(|n| n.child("pre-rulebase").is_some() || n.child("post-rulebase").is_some());
        bare.map(|n| n.inner_xml())
    });
    match (policy, own.rfind("</config>")) {
        (Some(policy), Some(end)) if !policy.trim().is_empty() => {
            format!("{}<panorama>{policy}</panorama>{}", &own[..end], &own[end..])
        }
        _ => own,
    }
}

/// The application definitions of the content release a device runs.
pub async fn applications(client: &Client) -> Result<Doc> {
    let reply = client.get("/config/predefined/application").await?;
    let list = reply.result().child("application").map(|n| n.to_xml());
    let xml = list.ok_or_else(|| Error::Malformed("no application definitions".into()))?;
    Doc::parse(xml.as_bytes()).map_err(|e| Error::Malformed(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_pushed_policy_once() {
        let own =
            Doc::parse(b"<response><result><config version='11.1.0'><shared/></config></result></response>")
                .unwrap();
        let config = config_of(&own).unwrap();
        for pushed in [
            "<result><policy><panorama><pre-rulebase><security/></pre-rulebase></panorama></policy></result>",
            "<result><policy><pre-rulebase><security/></pre-rulebase></policy></result>",
        ] {
            let doc = Doc::parse(pushed.as_bytes()).unwrap();
            let merged = Doc::parse(merge(config, doc.root()).as_bytes()).unwrap();
            assert!(merged.root().at("panorama/pre-rulebase/security").is_some(), "{pushed}");
        }
        let nothing = Doc::parse(b"<result/>").unwrap();
        assert_eq!(merge(config, nothing.root()), config.to_xml());
    }
}
