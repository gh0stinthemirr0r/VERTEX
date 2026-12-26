//! The rules one firewall evaluates, in the order it evaluates them.

use std::borrow::Cow;
use vertex_estate::{
    DecryptionRule, Device, DeviceId, Estate, EstateKind, Name, NatRule, Network, OtherRule, PbfRule,
    PolicyKind, RuleMeta, RuleRef, RuleTarget, Rulebase, ScopeId, ScopeKind, Section, SecurityRule, Zone,
};

/// Whose policy to look at.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Target {
    /// A device group or virtual system, as any firewall placed there would see it.
    Scope(ScopeId),
    /// One virtual system of one firewall, with its own zones and target filters.
    Device { device: DeviceId, vsys: Name },
}

#[derive(Debug, Clone)]
pub struct PolicyRule<'e> {
    /// Where the rule is defined; `None` for a rule that is only proposed.
    pub at: Option<RuleRef>,
    pub rule: Cow<'e, SecurityRule>,
}

impl PolicyRule<'_> {
    pub fn name(&self) -> &Name {
        &self.rule.meta.name
    }

    /// Where the configuration has it. Nothing for one that was made up.
    pub(crate) fn origin(&self) -> Option<*const SecurityRule> {
        match self.rule {
            Cow::Borrowed(r) => Some(std::ptr::from_ref(r)),
            Cow::Owned(_) => None,
        }
    }
}

/// Where a target sits, and the order its rulebases are evaluated in.
#[derive(Clone)]
pub struct Placement<'e> {
    pub estate: &'e Estate,
    /// Names in every rule resolve from here, because a device group's
    /// overrides apply to inherited rules too.
    pub scope: ScopeId,
    pub device: Option<&'e Device>,
    pub vsys: Option<Name>,
    pub network: Option<&'e Network>,
    order: Vec<(ScopeId, Section)>,
}

impl<'e> Placement<'e> {
    pub fn new(estate: &'e Estate, target: &Target) -> Option<Self> {
        let (scope, device, vsys) = match target {
            Target::Scope(s) => {
                let scope = estate.scopes.get(s.0 as usize)?;
                // A firewall's virtual system is a device in its own right.
                let own = (estate.kind == EstateKind::Firewall && scope.kind == ScopeKind::Vsys)
                    .then(|| estate.devices.first())
                    .flatten();
                (*s, own, own.map(|_| scope.name.clone()))
            }
            Target::Device { device, vsys } => {
                let d = estate.devices.get(device.0 as usize)?;
                let scope = d.bindings.iter().find(|(v, _)| v == vsys)?.1;
                (scope, Some(d), Some(vsys.clone()))
            }
        };
        let up = estate.lineage(scope);
        let order = up
            .iter()
            .rev()
            .map(|s| (*s, Section::Pre))
            .chain([(scope, Section::Local)])
            .chain(up.iter().map(|s| (*s, Section::Post)))
            .collect();
        let own = |d: &Device| vsys.as_ref().map_or(d.network, |v| d.network_of(v));
        let network = device.and_then(own).map(|n| estate.network(n));
        Some(Self { estate, scope, device, vsys, network, order })
    }

    /// Whether a rule applies here at all, because Panorama can limit it to
    /// certain firewalls. Nothing when that varies among the firewalls of a
    /// device group, or depends on tags.
    pub fn applies_here(&self, meta: &RuleMeta) -> Option<bool> {
        // A firewall only has rules that are meant for it.
        if meta.target.is_empty() && meta.target_tags.is_empty() || self.estate.kind == EstateKind::Firewall {
            return Some(true);
        }
        let device = self.device?;
        let here = |t: &RuleTarget| {
            t.serial == device.serial
                && (t.vsys.is_empty() || self.vsys.as_ref().is_none_or(|v| t.vsys.contains(v)))
        };
        if meta.target.iter().any(here) {
            return Some(!meta.target_negate);
        }
        meta.target_tags.is_empty().then_some(meta.target_negate)
    }

    /// Whether names mean the same here as there, and rules apply alike.
    pub(crate) fn is(&self, o: &Self) -> bool {
        fn same<T>(a: Option<&T>, b: Option<&T>) -> bool {
            a.map(std::ptr::from_ref) == b.map(std::ptr::from_ref)
        }
        std::ptr::eq(self.estate, o.estate)
            && self.scope == o.scope
            && self.vsys == o.vsys
            && same(self.device, o.device)
            && same(self.network, o.network)
    }

    /// The rulebases that count, in evaluation order.
    pub(crate) fn order(&self) -> &[(ScopeId, Section)] {
        &self.order
    }

    /// Rules of one kind in evaluation order.
    pub fn rules<T: HasMeta>(&self, of: impl Fn(&'e Rulebase) -> &'e [T]) -> Vec<(RuleRef, &'e T)> {
        let mut out = Vec::new();
        for (scope, section) in &self.order {
            let Some(rb) = self.estate.rulebase(*scope, *section) else { continue };
            for (i, rule) in of(rb).iter().enumerate() {
                if self.applies_here(rule.meta()) != Some(false) {
                    out.push((RuleRef { scope: *scope, section: *section, index: i as u32 }, rule));
                }
            }
        }
        out
    }

    pub fn nat(&self) -> Vec<(RuleRef, &'e NatRule)> {
        self.rules(|rb| &rb.nat)
    }

    pub fn pbf(&self) -> Vec<(RuleRef, &'e PbfRule)> {
        self.rules(|rb| &rb.pbf)
    }

    pub fn decryption(&self) -> Vec<(RuleRef, &'e DecryptionRule)> {
        self.rules(|rb| &rb.decryption)
    }

    /// Whether this place looks into any encrypted sessions.
    pub fn decrypts(&self) -> bool {
        self.decryption().iter().any(|(_, r)| r.decrypt && !r.meta.disabled)
    }

    /// Rules that say what an application is, instead of finding it out.
    pub fn overrides(&self) -> Vec<(RuleRef, &'e OtherRule)> {
        let mut all = self.rules(|rb| &rb.other);
        all.retain(|(_, r)| r.kind == PolicyKind::AppOverride);
        all
    }

    /// Zones on the firewalls below a device group. `None` while one of them is
    /// not known with its zones, because there may be more then.
    pub fn zones_below(&self, group: ScopeId) -> Option<Vec<&'e Name>> {
        let (zones, complete) = self.known_zones_below(group);
        (complete && !zones.is_empty()).then_some(zones)
    }

    /// The same as far as it is known, and whether that is all of them.
    pub fn known_zones_below(&self, group: ScopeId) -> (Vec<&'e Name>, bool) {
        let mut out = Vec::new();
        let mut complete = true;
        for d in self.estate.devices_under(group) {
            for (vsys, _) in d.bindings.iter().filter(|(_, s)| self.estate.lineage(*s).contains(&group)) {
                let zones = d.network_of(vsys).map(|n| &self.estate.network(n).zones);
                let own = zones.into_iter().flatten().filter(|z| z.vsys.as_ref().is_none_or(|v| v == vsys));
                let before = out.len();
                out.extend(own.map(|z| &z.name));
                complete &= out.len() > before;
            }
        }
        out.sort_unstable();
        out.dedup();
        (out, complete)
    }

    /// Zones of this virtual system.
    pub fn zones(&self) -> impl Iterator<Item = &'e Zone> {
        let vsys = self.vsys.clone();
        let zones = self.network.into_iter().flat_map(|n| n.zones.iter());
        zones.filter(move |z| z.vsys.is_none() || z.vsys == vsys)
    }
}

/// Rule types share the fields that decide where a rule applies.
pub trait HasMeta {
    fn meta(&self) -> &RuleMeta;
}

macro_rules! has_meta {
    ($($t:ty),*) => {$(impl HasMeta for $t { fn meta(&self) -> &RuleMeta { &self.meta } })*};
}
has_meta!(SecurityRule, NatRule, PbfRule, DecryptionRule, OtherRule);

/// An ordered security policy, ready to compile.
#[derive(Clone)]
pub struct PolicyView<'e> {
    pub place: Placement<'e>,
    pub rules: Vec<PolicyRule<'e>>,
}

impl<'e> std::ops::Deref for PolicyView<'e> {
    type Target = Placement<'e>;
    fn deref(&self) -> &Placement<'e> {
        &self.place
    }
}

impl<'e> PolicyView<'e> {
    pub fn new(estate: &'e Estate, target: &Target) -> Option<Self> {
        let place = Placement::new(estate, target)?;
        let mut rules: Vec<PolicyRule<'e>> = place
            .rules(|rb| &rb.security)
            .into_iter()
            .map(|(at, rule)| PolicyRule { at: Some(at), rule: Cow::Borrowed(rule) })
            .collect();
        // The nearest definition of each default rule replaces the others.
        for name in ["intrazone-default", "interzone-default"] {
            let found = estate.lineage(place.scope).into_iter().find_map(|s| {
                let defaults = &estate.scope(s).defaults;
                let i = defaults.iter().position(|r| &**r.meta.name == name)?;
                Some((RuleRef { scope: s, section: Section::Default, index: i as u32 }, &defaults[i]))
            });
            if let Some((at, rule)) = found {
                rules.push(PolicyRule { at: Some(at), rule: Cow::Borrowed(rule) });
            }
        }
        Some(Self { place, rules })
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    pub fn position(&self, at: RuleRef) -> Option<usize> {
        self.rules.iter().position(|r| r.at == Some(at))
    }

    pub fn position_of(&self, name: &str) -> Option<usize> {
        self.rules.iter().position(|r| &**r.name() == name)
    }

    /// Puts one more rule into a rulebase, before the rule with the index
    /// `before` or at its end, and tells its position. Nothing when that
    /// rulebase does not count here.
    pub fn insert(
        &mut self,
        scope: ScopeId,
        section: Section,
        before: Option<u32>,
        rule: SecurityRule,
    ) -> Option<usize> {
        let place = |scope: ScopeId, section: Section| self.order.iter().position(|o| *o == (scope, section));
        let wanted = (place(scope, section)?, before.unwrap_or(u32::MAX));
        // The default rules are in no rulebase and come after all of them.
        let after = |r: &PolicyRule<'_>| {
            r.at.is_some_and(|a| (place(a.scope, a.section).unwrap_or(usize::MAX), a.index) >= wanted)
        };
        let i = self.rules.iter().position(after).unwrap_or(self.rules.len());
        self.rules.insert(i, PolicyRule { at: None, rule: Cow::Owned(rule) });
        Some(i)
    }
}
