use obscura_js::runtime::ObscuraJsRuntime;
use serde_json::json;

fn runtime() -> ObscuraJsRuntime {
    let mut rt = ObscuraJsRuntime::new();
    rt.set_dom(obscura_dom::parse_html(
        "<!doctype html><html><body><p>probe</p></body></html>",
    ));
    rt.run_page_init();
    rt
}

/// Issue #1756: `navigator` in Chrome has no own properties (every member lives
/// on `Navigator.prototype`), and every page-visible builtin function has a
/// non-empty `name` matching its global, so `Function.prototype.toString` never
/// prints `function () { [native code] }`.
#[test]
fn navigator_members_live_on_the_prototype_and_masked_globals_are_named() {
    let mut rt = runtime();
    let result = rt
        .evaluate(
            r#"(() => {
        const hidden = new Set(globalThis.__obscura_hide_list || []);
        const unnamed = Object.getOwnPropertyNames(globalThis).filter((key) => {
          if (hidden.has(key)) return false;
          let value;
          try { value = globalThis[key]; } catch (e) { return false; }
          return typeof value === 'function' && value.name === ''
            && /\[native code\]$/.test(Function.prototype.toString.call(value));
        });
        return {
          navigatorOwn: Object.getOwnPropertyNames(navigator),
          unnamed: unnamed.sort(),
          setTimeoutName: setTimeout.name,
          fetchName: fetch.name,
          customEventName: CustomEvent.name,
          fetchSource: Function.prototype.toString.call(fetch),
          userAgentType: typeof navigator.userAgent,
          languageType: typeof navigator.language,
          pluginsLength: navigator.plugins.length,
          connectionType: typeof navigator.connection,
        };
    })()"#,
        )
        .unwrap();
    assert_eq!(result["navigatorOwn"], json!([]), "{result}");
    assert_eq!(result["unnamed"], json!([]), "{result}");
    assert_eq!(result["setTimeoutName"], json!("setTimeout"), "{result}");
    assert_eq!(result["fetchName"], json!("fetch"), "{result}");
    assert_eq!(result["customEventName"], json!("CustomEvent"), "{result}");
    assert_eq!(
        result["fetchSource"],
        json!("function fetch() { [native code] }"),
        "{result}"
    );
    assert_eq!(result["userAgentType"], json!("string"), "{result}");
    assert_eq!(result["languageType"], json!("string"), "{result}");
    assert_eq!(result["pluginsLength"], json!(5), "{result}");
    assert_eq!(result["connectionType"], json!("object"), "{result}");
}
