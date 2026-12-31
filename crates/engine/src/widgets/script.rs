//! Sandboxed scripts in Rhai, for widgets and scenes. A script can read live
//! values, change its widget's settings (`{prop.name}`) and ask for a few
//! things its theme lists as permissions. It has no files, no programs and no
//! other modules.
use super::values::prop;
use crate::{render::{Cx, Poster}, sources::{self, weather::Place, Sources}, trust};
use rhai::{packages::{Package, StandardPackage}, CallFnOptions, Dynamic, Engine, EvalAltResult, ImmutableString, Scope, AST};
use std::{cell::{Cell, RefCell}, collections::BTreeMap, rc::Rc, time::{Duration, Instant}};
use winthemr_theme::{binding::{DateTime, Lookup, Template, Value}, safe};

const TIME_LIMIT: Duration = Duration::from_millis(40);
const OPERATIONS: u64 = 300_000;
/// A script that keeps failing is switched off instead of filling the log.
const STRIKES: u32 = 3;

/// What a script asked for; the widgets component carries it out.
#[derive(Debug, Clone, PartialEq)]
pub enum Wish { Fetch { url: String, callback: String }, Media(String), Open(String), Copy(String) }

/// Where live values come from.
pub type Read = Box<dyn Fn(&str) -> Option<Value>>;
pub fn reads(sources: Rc<RefCell<Sources>>, place: Option<Place>) -> Read { Box::new(move |source| sources.borrow().get(source, place.as_ref())) }

type Props = BTreeMap<String, serde_json::Value>;
pub struct Shared { pub read: Read, pub props: Props, pub changed: bool, wishes: Vec<Wish> }

pub struct Script { engine: Engine, ast: AST, memory: Dynamic, pub shared: Rc<RefCell<Shared>>, deadline: Rc<Cell<Instant>>, strikes: u32, name: String }

type Fallible<T> = Result<T, Box<EvalAltResult>>;

impl Script {
    /// `extend` adds what only this kind of script can do.
    pub fn new(name: &str, source: &str, permissions: &[String], props: Props, read: Read, extend: impl FnOnce(&mut Engine)) -> Result<Self, String> {
        let shared = Rc::new(RefCell::new(Shared { read, props, changed: false, wishes: vec![] }));
        let deadline = Rc::new(Cell::new(Instant::now() + TIME_LIMIT));
        let mut engine = sandbox(&shared, &deadline, permissions);
        extend(&mut engine);
        let ast = engine.compile(source).map_err(|e| e.to_string())?;
        Ok(Self { engine, ast, memory: Dynamic::from_map(Default::default()), shared, deadline, strikes: 0, name: name.into() })
    }

    pub fn is_running(&self) -> bool { self.strikes < STRIKES }
    pub fn has(&self, function: &str) -> bool { self.ast.iter_functions().any(|f| f.name == function) }

    /// Runs a function if the script has it. `this` is a map that stays.
    pub fn call(&mut self, function: &str, args: impl rhai::FuncArgs) {
        if !self.is_running() || !self.has(function) { return; }
        self.deadline.set(Instant::now() + TIME_LIMIT);
        let options = CallFnOptions::new().eval_ast(false).bind_this_ptr(&mut self.memory);
        match self.engine.call_fn_with_options::<Dynamic>(options, &mut Scope::new(), &self.ast, function, args) {
            Ok(_) => self.strikes = 0,
            Err(e) => {
                self.strikes += 1;
                crate::log!("script of {}: {e}{}", self.name, if self.is_running() { "" } else { " (switched off)" });
            }
        }
    }
    pub fn take_wishes(&self) -> Vec<Wish> { std::mem::take(&mut self.shared.borrow_mut().wishes) }
}

fn sandbox(shared: &Rc<RefCell<Shared>>, deadline: &Rc<Cell<Instant>>, permissions: &[String]) -> Engine {
    // `new_raw` has no module loader and no printing.
    let mut e = Engine::new_raw();
    e.register_global_module(StandardPackage::new().as_shared_module());
    e.disable_symbol("eval").disable_symbol("import");
    e.set_max_operations(OPERATIONS).set_max_call_levels(24).set_max_expr_depths(48, 24)
        .set_max_string_size(64 << 10).set_max_array_size(4096).set_max_map_size(1024).set_max_variables(256).set_max_functions(64);
    let end = deadline.clone();
    e.on_progress(move |_| (Instant::now() > end.get()).then(|| "it took too long".into()));

    let s = shared.clone();
    e.register_fn("get", move |source: &str| look(&s, |l| l.get(source)).map_or(Dynamic::UNIT, to_script));
    let s = shared.clone();
    e.register_fn("text", move |template: &str| -> String { look(&s, |l| Template::parse_or_plain(template).render(l)) });
    let s = shared.clone();
    e.register_fn("prop", move |name: &str| s.borrow().props.get(name).and_then(prop).map_or(Dynamic::UNIT, to_script));
    let s = shared.clone();
    e.register_fn("set", move |name: &str, value: Dynamic| {
        let mut s = s.borrow_mut();
        let value = from_script(&value);
        if s.props.len() < 256 && s.props.get(name) != Some(&value) { s.props.insert(name.into(), value); s.changed = true; }
    });
    let mut wish = |name: &'static str, permission: &'static str, make: fn(String) -> Wish| {
        let (s, allowed) = (shared.clone(), permissions.iter().any(|p| p == permission));
        e.register_fn(name, move |what: ImmutableString| -> Fallible<()> { wish_for(&s, allowed, permission, make(what.to_string())) });
    };
    wish("media", "media", Wish::Media);
    wish("open", "launch", Wish::Open);
    wish("copy", "clipboard", Wish::Copy);
    let (s, allowed) = (shared.clone(), permissions.iter().any(|p| p == "network"));
    e.register_fn("fetch", move |url: ImmutableString, callback: ImmutableString| -> Fallible<()> {
        wish_for(&s, allowed, "network", Wish::Fetch { url: url.to_string(), callback: callback.to_string() })
    });
    e
}

fn wish_for(s: &Rc<RefCell<Shared>>, allowed: bool, permission: &str, wish: Wish) -> Fallible<()> {
    if !allowed { return Err(format!("this needs the \"{permission}\" permission").into()); }
    let mut s = s.borrow_mut();
    // Nobody needs more than a few per call.
    if s.wishes.len() < 4 { s.wishes.push(wish); }
    Ok(())
}

struct Seen<'a>(&'a Shared);
impl Lookup for Seen<'_> {
    fn get(&self, source: &str) -> Option<Value> {
        match source.strip_prefix("prop.").or(source.strip_prefix("state.")) { Some(name) => prop(self.0.props.get(name)?), None => (self.0.read)(source) }
    }
    fn now(&self) -> DateTime { sources::local_now() }
}
fn look<T>(s: &Rc<RefCell<Shared>>, read: impl FnOnce(&dyn Lookup) -> T) -> T { read(&Seen(&s.borrow())) }

pub fn to_script(v: Value) -> Dynamic {
    match v { Value::Text(t) => t.into(), Value::Number(n) | Value::Duration(n) => n.into(), Value::Bool(b) => b.into(), Value::Time(t) => t.unix().into() }
}
pub fn from_script(v: &Dynamic) -> serde_json::Value {
    if let Ok(b) = v.as_bool() { b.into() } else if let Ok(i) = v.as_int() { i.into() } else if let Ok(f) = v.as_float() { if f.fract() == 0.0 && f.abs() < 1e15 { (f as i64).into() } else { f.into() } } else { v.to_string().into() }
}

/// Live sources a script mentions, so they are read while it runs.
pub fn sources_in(script: &str) -> Vec<String> {
    script.split('"').skip(1).step_by(2).flat_map(|quoted| {
        let template = if quoted.contains('{') { quoted.to_string() } else { format!("{{{quoted}}}") };
        Template::parse(&template).map(|t| t.sources().map(String::from).collect::<Vec<_>>()).unwrap_or_default()
    }).collect()
}

/// The permissions a script really has. A theme from somebody else asks first;
/// `trust::Answer` tells the component when that is decided.
pub fn granted(cx: &Cx, component: &'static str, what: &str, source: &str, wanted: &[String]) -> Vec<String> {
    if cx.theme.trusted || wanted.is_empty() { return wanted.to_vec(); }
    let mut hash = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(&(source, wanted), &mut hash);
    let key = format!("script:{:016x}", std::hash::Hasher::finish(&hash));
    if trust::is_allowed(&key) { return wanted.to_vec(); }
    let wants: Vec<_> = wanted.iter().map(|p| match p.as_str() { "network" => "use the internet", "media" => "control your music", "launch" => "open things", "clipboard" => "copy text to the clipboard", _ => "do something this WinThemr does not know" }).collect();
    trust::ask(&cx.poster, Some(component), key, format!("{} in the theme \"{}\" wants to {}.\n\nAllow this?", safe::one_line(what, 60), safe::one_line(&cx.theme.theme.meta.name, 60), wants.join(", ")));
    vec![]
}

/// Sent back when a download is there. `owner` is the widget's id.
pub struct Fetched { pub owner: String, pub callback: String, pub body: String }
pub fn fetch(poster: &Poster, component: &'static str, owner: String, url: String, callback: String, trusted: bool) {
    let poster = poster.clone();
    let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
        let body = sources::http::get(&url, trusted).unwrap_or_else(|e| { crate::log!("fetch: {e:#}"); String::new() });
        poster.to(component, Fetched { owner, callback, body });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(source: &str, permissions: &[&str]) -> Result<Script, String> {
        let (host, _keep) = crate::render::test_poster();
        let sources = Rc::new(RefCell::new(Sources::new(host)));
        let mut s = Script::new("test", source, &permissions.iter().map(|p| p.to_string()).collect::<Vec<_>>(), [("n".to_string(), 1.into())].into(), reads(sources, None), |_| {})?;
        s.call("start", ());
        Ok(s)
    }
    #[test]
    fn changes_props_and_remembers() {
        let mut s = run(r#"fn start() { this.count = 5; } fn tick() { this.count += 1; set("n", prop("n") + this.count); }"#, &[]).unwrap();
        s.call("tick", ());
        s.call("tick", ());
        assert_eq!(s.shared.borrow().props["n"].as_f64(), Some(14.0));
    }
    #[test]
    fn endless_loops_are_stopped_and_switched_off() {
        let mut s = run("fn tick() { loop { } }", &[]).unwrap();
        let begin = Instant::now();
        for _ in 0..5 { s.call("tick", ()); }
        assert!(!s.is_running() && begin.elapsed() < Duration::from_secs(1));
    }
    #[test]
    fn memory_is_limited() {
        let mut s = run(r#"fn tick() { let a = "xxxxxxxx"; loop { a += a; } }"#, &[]).unwrap();
        for _ in 0..3 { s.call("tick", ()); }
        assert!(!s.is_running());
    }
    #[test]
    fn permissions_are_needed() {
        let mut s = run(r#"fn tick() { fetch("https://example.com", "got"); }"#, &[]).unwrap();
        s.call("tick", ());
        assert!(s.take_wishes().is_empty());
        let mut s = run(r#"fn tick() { fetch("https://example.com", "got"); }"#, &["network"]).unwrap();
        s.call("tick", ());
        assert_eq!(s.take_wishes().len(), 1);
    }
    #[test]
    fn no_files_and_no_eval() {
        assert!(run(r#"import "secret" as s;"#, &[]).is_err());
        assert!(run(r#"fn tick() { eval("1"); }"#, &[]).is_err());
    }
    #[test]
    fn finds_the_sources_it_reads() {
        assert_eq!(sources_in(r#"set("a", get("cpu.percent")); text("{ram.used:size}"); "hello""#), ["cpu.percent", "ram.used"]);
    }
}
