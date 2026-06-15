use gtmpl::{Context, FuncError, Template, Value};

fn add(args: &[Value]) -> Result<Value, FuncError> {
    let sum: i64 = args
        .iter()
        .map(|a| match a {
            Value::Number(n) => n.as_i64().unwrap_or(0),
            _ => 0,
        })
        .sum();
    Ok(sum.into())
}

fn render(tmpl: &str, data: impl Into<Value>) -> Result<String, String> {
    let mut t = Template::default();
    t.add_func("add", add);
    t.parse(tmpl).map_err(|e| e.to_string())?;
    let mut w: Vec<u8> = vec![];
    t.execute(&mut w, &Context::from(data.into()))
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8(w).unwrap())
}

#[test]
fn assign_simple() {
    assert_eq!(
        render("{{ $x := 0 }}{{ $x = 1 }}{{ $x }}", Value::NoValue).unwrap(),
        "1"
    );
}

#[test]
fn assign_accumulates_across_range() {
    let data = Value::from(vec![1, 2, 3]);
    assert_eq!(
        render(
            "{{ $n := 0 }}{{ range . }}{{ $n = (add $n 1) }}{{ end }}{{ $n }}",
            data
        )
        .unwrap(),
        "3"
    );
}

#[test]
fn assign_tracks_last_index() {
    let data = Value::from(vec!["a", "u", "b", "u", "c"]);
    assert_eq!(
        render(
            "{{ $last := -1 }}{{ range $i, $m := . }}{{ if eq $m \"u\" }}{{ $last = $i }}{{ end }}{{ end }}{{ $last }}",
            data
        )
        .unwrap(),
        "3"
    );
}

#[test]
fn assign_undeclared_is_error() {
    assert!(render("{{ $undeclared = 1 }}", Value::NoValue).is_err());
}

#[test]
fn declaration_still_scoped_to_block() {
    // `:=` inside range must NOT leak out, contrasting with `=`.
    let data = Value::from(vec![1, 2, 3]);
    assert_eq!(
        render(
            "{{ $n := 0 }}{{ range . }}{{ $n := (add $n 1) }}{{ end }}{{ $n }}",
            data
        )
        .unwrap(),
        "0"
    );
}
