//! The filter language for rule tables.
//!
//! `src:10.1.0.0/16 app:ssl -disabled hits=0` reads as it looks. `:` asks
//! whether a rule could match the value, `=` whether it says exactly that,
//! `<=` whether it stays inside the value and `>=` whether it covers it.

use crate::analysis::Standing;
use crate::view::PolicyView;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vertex_estate::catalog::Catalog;
use vertex_estate::{AddressMatch, Inspection, Name, Resolver, SecurityRule};
use vertex_net::{IpSet, ProtoPort, ServiceSet, proto_number};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize, TS)]
#[error("{message}")]
#[serde(rename_all = "camelCase")]
pub struct FilterError {
    /// Where in the text, in characters.
    pub at: u32,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Text,
    Name,
    Description,
    Tag,
    From,
    To,
    Zone,
    Source,
    Destination,
    Address,
    User,
    Application,
    Service,
    Category,
    Action,
    Profile,
    Log,
    Disabled,
    Hits,
    Idle,
    Position,
    Status,
    Schedule,
}

/// Names a field answers to, with what it is for.
const FIELDS: &[(&[&str], Field, &str)] = &[
    (&["name"], Field::Name, "Rule name"),
    (&["description", "desc"], Field::Description, "Description"),
    (&["tag"], Field::Tag, "Tag or group"),
    (&["from"], Field::From, "Source zone"),
    (&["to"], Field::To, "Destination zone"),
    (&["zone"], Field::Zone, "Either zone"),
    (&["src", "source"], Field::Source, "Source address, network or object"),
    (&["dst", "dest", "destination"], Field::Destination, "Destination address, network or object"),
    (&["addr", "address", "ip"], Field::Address, "Either address"),
    (&["user"], Field::User, "User or group"),
    (&["app", "application"], Field::Application, "Application"),
    (&["service", "port", "svc"], Field::Service, "Port such as 443 or udp/53, or a service object"),
    (&["url", "category"], Field::Category, "URL category"),
    (&["action"], Field::Action, "allow, deny, drop, reset or block"),
    (&["profile", "profiles"], Field::Profile, "Security profile, group, or none"),
    (&["log", "logging"], Field::Log, "start, end, forward or none"),
    (&["disabled"], Field::Disabled, "yes or no"),
    (&["hits"], Field::Hits, "Sessions matched, such as hits=0 or hits>1000"),
    (&["idle"], Field::Idle, "Days without a match, such as idle>=90"),
    (&["pos", "position", "n"], Field::Position, "Place in the policy"),
    (&["status", "is"], Field::Status, "needed, shadowed, redundant or inactive"),
    (&["schedule"], Field::Schedule, "Schedule name, or none"),
];

/// A field for completion lists.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FieldHelp {
    pub name: String,
    pub aliases: Vec<String>,
    pub about: String,
}

pub fn fields() -> Vec<FieldHelp> {
    let help = |(names, _, about): &(&[&str], Field, &str)| FieldHelp {
        name: names[0].to_owned(),
        aliases: names[1..].iter().map(|s| (*s).to_owned()).collect(),
        about: (*about).to_owned(),
    };
    FIELDS.iter().map(help).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    /// Could match.
    Has,
    Is,
    Inside,
    Covers,
    Less,
    More,
}

#[derive(Debug, Clone)]
enum Value {
    Any,
    Number(u64),
    Text(String),
    Ips(IpSet),
    Ports(ServiceSet),
}

#[derive(Debug, Clone)]
enum Expr {
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Not(Box<Expr>),
    Test { field: Field, op: Op, values: Vec<Value> },
}

/// A parsed filter.
#[derive(Debug, Clone)]
pub struct Filter {
    root: Expr,
}

// ----------------------------------------------------------------- parsing ---

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Open,
    Close,
    Not,
    And,
    Or,
    /// A word, with quotes removed, and where an operator splits it.
    Word {
        text: String,
        split: Option<(usize, usize, Op)>,
        quoted: bool,
    },
}

fn fail<T>(at: usize, message: impl Into<String>) -> Result<T, FilterError> {
    Err(FilterError { at: at as u32, message: message.into() })
}

fn tokens(text: &str) -> Result<Vec<(usize, Token)>, FilterError> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        match chars[i] {
            c if c.is_whitespace() => i += 1,
            '(' => {
                out.push((start, Token::Open));
                i += 1;
            }
            ')' => {
                out.push((start, Token::Close));
                i += 1;
            }
            '-' | '!' => {
                out.push((start, Token::Not));
                i += 1;
            }
            _ => {
                let mut word = String::new();
                let mut split = None;
                let mut quoted = false;
                while i < chars.len() {
                    let c = chars[i];
                    if c == '"' {
                        let open = i;
                        i += 1;
                        while i < chars.len() && chars[i] != '"' {
                            word.push(chars[i]);
                            i += 1;
                        }
                        if i == chars.len() {
                            return fail(open, "This quote is never closed.");
                        }
                        quoted = true;
                        i += 1;
                        continue;
                    }
                    if c.is_whitespace() || c == '(' || c == ')' {
                        break;
                    }
                    if split.is_none() && !quoted {
                        let next = chars.get(i + 1).copied();
                        let op = match (c, next) {
                            ('<', Some('=')) => Some((2, Op::Inside)),
                            ('>', Some('=')) => Some((2, Op::Covers)),
                            (':', _) => Some((1, Op::Has)),
                            ('=', _) => Some((1, Op::Is)),
                            ('<', _) => Some((1, Op::Less)),
                            ('>', _) => Some((1, Op::More)),
                            _ => None,
                        };
                        // An IPv6 address also contains colons, but no known field before them.
                        if let Some((len, op)) = op.filter(|_| field_named(&word).is_some() || c != ':') {
                            split = Some((word.len(), len, op));
                            i += len;
                            continue;
                        }
                    }
                    word.push(c);
                    i += 1;
                }
                let token = match (split, quoted, word.as_str()) {
                    (None, false, "AND" | "and") => Token::And,
                    (None, false, "OR" | "or" | "||") => Token::Or,
                    (None, false, "NOT" | "not") => Token::Not,
                    _ => Token::Word { text: word, split, quoted },
                };
                out.push((start, token));
            }
        }
    }
    Ok(out)
}

fn field_named(name: &str) -> Option<Field> {
    let name = name.to_lowercase();
    FIELDS.iter().find(|(names, _, _)| names.contains(&name.as_str())).map(|(_, f, _)| *f)
}

struct Parser<'t> {
    tokens: &'t [(usize, Token)],
    at: usize,
    end: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at).map(|(_, t)| t)
    }

    fn position(&self) -> usize {
        self.tokens.get(self.at).map_or(self.end, |(p, _)| *p)
    }

    fn or(&mut self) -> Result<Expr, FilterError> {
        let mut list = vec![self.and()?];
        while self.peek() == Some(&Token::Or) {
            self.at += 1;
            list.push(self.and()?);
        }
        Ok(if list.len() == 1 { list.remove(0) } else { Expr::Or(list) })
    }

    fn and(&mut self) -> Result<Expr, FilterError> {
        let mut list = Vec::new();
        loop {
            match self.peek() {
                None | Some(Token::Or | Token::Close) => break,
                Some(Token::And) if !list.is_empty() => self.at += 1,
                _ => list.push(self.unary()?),
            }
        }
        match list.len() {
            0 => fail(self.position(), "Something is missing here."),
            1 => Ok(list.remove(0)),
            _ => Ok(Expr::And(list)),
        }
    }

    fn unary(&mut self) -> Result<Expr, FilterError> {
        let at = self.position();
        match self.peek().cloned() {
            Some(Token::Not) => {
                self.at += 1;
                Ok(Expr::Not(Box::new(self.unary()?)))
            }
            Some(Token::Open) => {
                self.at += 1;
                let inner = self.or()?;
                if self.peek() != Some(&Token::Close) {
                    return fail(at, "This parenthesis is never closed.");
                }
                self.at += 1;
                Ok(inner)
            }
            Some(Token::Word { text, split, quoted }) => {
                self.at += 1;
                test(at, &text, split, quoted)
            }
            _ => fail(at, "Expected a word or a field."),
        }
    }
}

/// `443`, `udp/53`, `tcp/8000-8080`.
fn ports(text: &str) -> Option<ServiceSet> {
    let (protocol, rest) = match text.split_once('/') {
        Some((p, rest)) => (Some(proto_number(p)?), rest),
        None => (None, text),
    };
    let (lo, hi) = rest.split_once('-').unwrap_or((rest, rest));
    let (lo, hi) = (lo.parse::<u16>().ok()?, hi.parse::<u16>().ok()?);
    let range = |p| (ProtoPort::new(p, lo), ProtoPort::new(p, hi));
    Some(match protocol {
        Some(p) => ServiceSet::from_ranges(vec![range(p)]),
        None => ServiceSet::from_ranges(vec![range(6), range(17)]),
    })
}

fn test(at: usize, text: &str, split: Option<(usize, usize, Op)>, quoted: bool) -> Result<Expr, FilterError> {
    let Some((len, width, op)) = split else {
        // An address on its own means either side; anything else is free text.
        if let Ok(ips) = IpSet::parse(text) {
            let values = vec![Value::Ips(ips)];
            return Ok(Expr::Test { field: Field::Address, op: Op::Has, values });
        }
        if let Some((name, _)) = text.split_once(':').filter(|(n, _)| !quoted && !n.is_empty()) {
            return fail(at, format!("There is no field called ‘{name}’."));
        }
        // `disabled` and `shadowed` read naturally without a field.
        let lower = text.to_lowercase();
        let values = vec![Value::Text(lower.clone())];
        return Ok(match lower.as_str() {
            "disabled" => {
                Expr::Test { field: Field::Disabled, op: Op::Is, values: vec![Value::Text("yes".into())] }
            }
            "needed" | "shadowed" | "redundant" | "inactive" => {
                Expr::Test { field: Field::Status, op: Op::Is, values }
            }
            _ => Expr::Test { field: Field::Text, op: Op::Has, values },
        });
    };
    let (name, value) = text.split_at(len);
    let Some(field) = field_named(name) else {
        return fail(at, format!("There is no field called ‘{name}’."));
    };
    let start = at + name.chars().count() + width;
    if value.is_empty() {
        return fail(start, format!("‘{name}’ needs a value."));
    }
    // Some fields know only these words. Others would find nothing, which is no answer.
    let words: &[&str] = match field {
        Field::Status => &["needed", "shadowed", "redundant", "inactive", "undecided"],
        Field::Disabled => &["yes", "no", "true", "false"],
        Field::Action => {
            &["allow", "block", "deny", "drop", "reset", "reset-client", "reset-server", "reset-both"]
        }
        _ => &[],
    };
    let numeric = matches!(field, Field::Hits | Field::Idle | Field::Position);
    let ordered = matches!(op, Op::Less | Op::More | Op::Inside | Op::Covers);
    let sets = matches!(field, Field::Source | Field::Destination | Field::Address | Field::Service);
    if ordered && !numeric && !(sets && matches!(op, Op::Inside | Op::Covers)) {
        return fail(at, format!("‘{name}’ cannot be compared that way."));
    }
    let mut values = Vec::new();
    for v in value.split(',').filter(|v| !v.is_empty()) {
        values.push(match field {
            _ if v.eq_ignore_ascii_case("any") && !numeric => Value::Any,
            _ if !words.is_empty() && !words.contains(&v.to_lowercase().as_str()) => {
                return fail(start, format!("‘{v}’ is none of {}.", words.join(", ")));
            }
            Field::Hits | Field::Idle | Field::Position => match v.replace('_', "").parse() {
                Ok(n) => Value::Number(n),
                Err(_) => return fail(start, format!("‘{v}’ is not a number.")),
            },
            Field::Source | Field::Destination | Field::Address => match IpSet::parse(v) {
                Ok(ips) => Value::Ips(ips),
                Err(_) if ordered => return fail(start, format!("‘{v}’ is not an address or network.")),
                Err(_) => Value::Text(v.to_lowercase()),
            },
            Field::Service => match ports(v) {
                Some(p) => Value::Ports(p),
                None if ordered => return fail(start, format!("‘{v}’ is not a port or range.")),
                None => Value::Text(v.to_lowercase()),
            },
            _ => Value::Text(v.to_lowercase()),
        });
    }
    if values.is_empty() {
        return fail(start, format!("‘{name}’ needs a value."));
    }
    Ok(Expr::Test { field, op, values })
}

impl Filter {
    /// Parses a filter. Empty text matches everything.
    pub fn parse(text: &str) -> Result<Self, FilterError> {
        let tokens = tokens(text)?;
        if tokens.is_empty() {
            return Ok(Self { root: Expr::And(Vec::new()) });
        }
        let mut p = Parser { tokens: &tokens, at: 0, end: text.chars().count() };
        let root = p.or()?;
        if p.at < tokens.len() {
            return fail(p.position(), "This parenthesis was never opened.");
        }
        Ok(Self { root })
    }

    /// Whether it asks for the verdict on rules, which has to be worked out.
    pub fn asks_verdicts(&self) -> bool {
        self.root.asks(Field::Status)
    }

    /// Whether it asks how often or when rules matched, which only firewalls know.
    pub fn asks_hits(&self) -> bool {
        self.root.asks(Field::Hits) || self.root.asks(Field::Idle)
    }
}

impl Expr {
    fn asks(&self, wanted: Field) -> bool {
        match self {
            Self::And(all) | Self::Or(all) => all.iter().any(|e| e.asks(wanted)),
            Self::Not(e) => e.asks(wanted),
            Self::Test { field, .. } => *field == wanted,
        }
    }
}

// --------------------------------------------------------------- evaluation ---

/// What a filter needs to know about each rule, resolved once.
pub struct RuleIndex {
    rows: Vec<Facts>,
}

struct Facts {
    text: String,
    source: AddressMatch,
    destination: AddressMatch,
    any_service: bool,
    ports: ServiceSet,
    any_app: bool,
    apps: Vec<Name>,
}

/// Facts that change without the configuration changing.
#[derive(Default, Clone, Copy)]
pub struct Live<'a> {
    pub hits: Option<&'a [Option<u64>]>,
    /// Days since each rule matched last.
    pub idle: Option<&'a [Option<u32>]>,
    pub standings: Option<&'a [Standing]>,
}

impl RuleIndex {
    pub fn new(view: &PolicyView<'_>) -> Self {
        let decrypts = view.decrypts();
        let rows = view
            .rules
            .par_chunks(256)
            .flat_map_iter(|chunk| {
                let resolver = Resolver::new(view.estate, view.scope);
                chunk.iter().map(|r| Facts::new(&r.rule, &resolver, decrypts)).collect::<Vec<_>>()
            })
            .collect();
        Self { rows }
    }

    /// Positions of the rules a filter selects, in policy order.
    pub fn select(&self, view: &PolicyView<'_>, filter: &Filter, live: Live<'_>) -> Vec<u32> {
        let test = |i: &usize| {
            let row = Row {
                i: *i,
                facts: &self.rows[*i],
                rule: &view.rules[*i].rule,
                live,
                catalog: &view.estate.catalog,
            };
            row.matches(&filter.root)
        };
        (0..self.rows.len()).into_par_iter().with_min_len(512).filter(test).map(|i| i as u32).collect()
    }
}

impl Facts {
    fn new(r: &SecurityRule, resolver: &Resolver<'_>, decrypts: bool) -> Self {
        let on = &r.on;
        let mut text = String::new();
        let lists =
            [&on.from, &on.to, &on.source, &on.destination, &on.applications, &on.services, &on.users];
        let words = [&r.meta.name.0].into_iter().chain(&r.meta.description).chain(&r.meta.tags);
        for w in words.chain(&r.meta.group_tag).chain(lists.into_iter().flatten()).chain(&on.categories) {
            if &**w != "any" {
                text.push_str(&w.to_lowercase());
                text.push('\n');
            }
        }
        let side = |names: &[Name], negate: bool| {
            let mut m = resolver.addresses(names);
            if negate {
                m.any = false;
                m.ips = m.ips.complement();
            }
            m
        };
        let services = resolver.services(&on.services);
        let apps = resolver.applications(&on.applications);
        let mut ports = services.ports.clone();
        if services.application_default {
            let secure = |a: &Name| resolver.secure_ports(a).filter(|_| decrypts);
            for a in &apps.apps {
                for set in resolver.default_ports(a).into_iter().chain(secure(a)) {
                    ports = ports.union(&set);
                }
            }
        }
        Self {
            text,
            source: side(&on.source, on.negate_source),
            destination: side(&on.destination, on.negate_destination),
            // With any application, the default ports can be any port.
            any_service: services.any || (services.application_default && apps.any),
            ports,
            any_app: apps.any,
            // What a filter may select counts as well: a search should find it.
            apps: apps.apps.into_iter().chain(apps.open_filters.into_iter().flat_map(|f| f.maybe)).collect(),
        }
    }
}

struct Row<'a> {
    i: usize,
    facts: &'a Facts,
    rule: &'a SecurityRule,
    live: Live<'a>,
    catalog: &'a Catalog,
}

fn compare(op: Op, have: u64, want: u64) -> bool {
    match op {
        Op::Has | Op::Is => have == want,
        Op::Inside => have <= want,
        Op::Covers => have >= want,
        Op::Less => have < want,
        Op::More => have > want,
    }
}

impl Row<'_> {
    fn matches(&self, e: &Expr) -> bool {
        match e {
            Expr::And(l) => l.iter().all(|e| self.matches(e)),
            Expr::Or(l) => l.iter().any(|e| self.matches(e)),
            Expr::Not(e) => !self.matches(e),
            Expr::Test { field, op, values } => values.iter().any(|v| self.test(*field, *op, v)),
        }
    }

    /// Whether a list of names contains a value, in full or in part.
    fn named(&self, list: &[Name], op: Op, v: &Value) -> bool {
        let is_any = list.is_empty() || list.iter().any(|n| &**n == "any");
        match v {
            Value::Any => is_any,
            Value::Text(t) => list.iter().any(|n| {
                let n = n.to_lowercase();
                if op == Op::Is { n == *t } else { n.contains(t.as_str()) }
            }),
            _ => false,
        }
    }

    fn address(&self, m: &AddressMatch, names: &[Name], op: Op, v: &Value) -> bool {
        match v {
            Value::Any => m.any,
            Value::Text(t) => names.iter().any(|n| {
                let n = n.to_lowercase();
                if op == Op::Is { n == *t } else { n.contains(t.as_str()) }
            }),
            Value::Ips(ips) => match op {
                Op::Is => !m.any && m.symbols.is_empty() && m.ips == *ips,
                Op::Inside => !m.any && m.symbols.is_empty() && !m.ips.is_empty() && m.ips.is_subset(ips),
                Op::Covers => m.any || ips.is_subset(&m.ips),
                _ => m.any || m.ips.overlaps(ips),
            },
            _ => false,
        }
    }

    fn test(&self, field: Field, op: Op, v: &Value) -> bool {
        let r = self.rule;
        let f = self.facts;
        let on = &r.on;
        let word = |t: &str| matches!(v, Value::Text(w) if w == t);
        match field {
            Field::Text => matches!(v, Value::Text(t) if f.text.contains(t.as_str())),
            Field::Name => self.named(std::slice::from_ref(&r.meta.name.0), op, v),
            Field::Description => match (&r.meta.description, word("none")) {
                (None, none) => none,
                (Some(d), false) => self.named(std::slice::from_ref(d), op, v),
                _ => false,
            },
            Field::Tag => {
                let bare = r.meta.tags.is_empty() && r.meta.group_tag.is_none();
                (bare && word("none"))
                    || (!bare
                        && (self.named(&r.meta.tags, op, v)
                            || r.meta
                                .group_tag
                                .as_ref()
                                .is_some_and(|g| self.named(std::slice::from_ref(g), op, v))))
            }
            Field::From => {
                self.named(&on.from, op, v) || (op == Op::Has && self.named(&on.from, op, &Value::Any))
            }
            Field::To => self.named(&on.to, op, v) || (op == Op::Has && self.named(&on.to, op, &Value::Any)),
            Field::Zone => self.test(Field::From, op, v) || self.test(Field::To, op, v),
            Field::Source => self.address(&f.source, &on.source, op, v),
            Field::Destination => self.address(&f.destination, &on.destination, op, v),
            Field::Address => self.test(Field::Source, op, v) || self.test(Field::Destination, op, v),
            Field::User => self.named(&on.users, op, v),
            Field::Application => match v {
                Value::Any => f.any_app,
                Value::Text(t) if op == Op::Is => on.applications.iter().any(|n| n.eq_ignore_ascii_case(t)),
                Value::Text(t) => {
                    let container = self.catalog.container_of(t);
                    f.any_app
                        || f.apps.iter().any(|a| **a == **t || container.is_some_and(|c| **a == *c))
                        || self.named(&on.applications, op, v)
                }
                _ => false,
            },
            Field::Service => match v {
                Value::Any => on.services.iter().any(|s| &**s == "any"),
                Value::Text(_) => self.named(&on.services, op, v),
                Value::Ports(p) => match op {
                    Op::Is => !f.any_service && f.ports == *p,
                    Op::Inside => !f.any_service && !f.ports.is_empty() && f.ports.is_subset(p),
                    Op::Covers => f.any_service || p.is_subset(&f.ports),
                    _ => f.any_service || f.ports.overlaps(p),
                },
                _ => false,
            },
            Field::Category => self.named(&on.categories, op, v),
            Field::Action => match v {
                Value::Text(t) => match t.as_str() {
                    "block" => !r.action.is_allow(),
                    "reset" => r.action.as_str().starts_with("reset"),
                    t => r.action.as_str() == t,
                },
                _ => false,
            },
            Field::Profile => match &r.inspection {
                i if i.is_none() => word("none"),
                Inspection::Group(g) => self.named(std::slice::from_ref(g), op, v),
                Inspection::Profiles(p) => p.iter().any(|(_, n)| self.named(std::slice::from_ref(n), op, v)),
                Inspection::None => false,
            },
            Field::Log => match v {
                Value::Text(t) => match t.as_str() {
                    "none" | "no" => !r.log_start && !r.log_end,
                    "start" => r.log_start,
                    "end" => r.log_end,
                    "forward" => r.log_forwarding.is_some(),
                    _ => {
                        r.log_forwarding.as_ref().is_some_and(|p| self.named(std::slice::from_ref(p), op, v))
                    }
                },
                _ => false,
            },
            Field::Disabled => (word("yes") || word("true")) == r.meta.disabled,
            Field::Hits => match (self.live.hits.and_then(|h| h.get(self.i).copied().flatten()), v) {
                (Some(have), Value::Number(want)) => compare(op, have, *want),
                _ => false,
            },
            Field::Idle => match (self.live.idle.and_then(|d| d.get(self.i).copied().flatten()), v) {
                (Some(days), Value::Number(want)) => compare(op, days.into(), *want),
                _ => false,
            },
            Field::Position => matches!(v, Value::Number(n) if compare(op, self.i as u64 + 1, *n)),
            Field::Status => match self.live.standings.and_then(|s| s.get(self.i)) {
                None => false,
                Some(s) => word(match s {
                    Standing::Needed { .. } => "needed",
                    Standing::Shadowed { .. } => "shadowed",
                    Standing::Redundant { .. } => "redundant",
                    Standing::Inactive => "inactive",
                    Standing::Undecided => "undecided",
                }),
            },
            Field::Schedule => match &r.meta.schedule {
                None => word("none"),
                Some(s) => self.named(std::slice::from_ref(s), op, v),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_at_mistakes() {
        let error = |t: &str| Filter::parse(t).unwrap_err();
        assert_eq!(error("app:ssl colour:red").at, 8);
        assert_eq!(error("(app:ssl").at, 0);
        assert_eq!(error("app:ssl)").at, 7);
        assert_eq!(error("name:\"x").at, 5);
        assert_eq!(error("hits>many").at, 5);
        assert_eq!(error("app:").at, 4);
        assert_eq!(error("app<=ssl").at, 0);
        assert!(error("a OR").message.contains("missing"));
        assert_eq!(error("is:shadow").at, 3);
        assert!(error("action:permit").message.contains("‘permit’ is none of allow"));
    }

    #[test]
    fn tells_what_it_needs_to_know() {
        let needs = |t: &str| {
            let f = Filter::parse(t).unwrap();
            (f.asks_verdicts(), f.asks_hits())
        };
        assert_eq!(needs("app:ssl -disabled"), (false, false));
        assert_eq!(needs("app:ssl (shadowed OR -hits>0)"), (true, true));
        assert_eq!(needs("app:ssl idle>=90"), (false, true));
        assert_eq!(needs("-is:needed"), (true, false));
    }

    #[test]
    fn reads_addresses_with_colons() {
        assert!(matches!(
            Filter::parse("2001:db8::1").unwrap().root,
            Expr::Test { field: Field::Address, .. }
        ));
        assert!(matches!(
            Filter::parse("src:2001:db8::/32").unwrap().root,
            Expr::Test { field: Field::Source, op: Op::Has, .. }
        ));
    }
}
