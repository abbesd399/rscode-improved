//! Built-in C/C++ IntelliSense (autocomplete suggestions, snippets, member completion) and real-time syntax/semantic
//! diagnostics (red error squiggles, hover tooltips, Problems panel markers) directly in the RSCode workbench.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Duration;

use gpui::Context;
use serde_json::{Value, json};

use super::Workbench;
use crate::editor::{OpenEditor, Position, utf16_column};
use crate::markers::{ERROR, ReadOptions, WARNING};
use crate::suggest::{INSERT_AS_SNIPPET, KIND_KEYWORD, KIND_SNIPPET};

/// Built-in C/C++ completion provider handle (below `UNSUPPORTED_SETTINGS_PROVIDER`).
pub(super) const CPP_INTELLISENSE_PROVIDER: u64 = u64::MAX - 6;
const CPP_DIAGNOSTICS_OWNER: &str = "cpp";
const CPP_DIAGNOSTICS_DELAY: Duration = Duration::from_millis(220);
const CPP_COMPILER_IDLE_DELAY: Duration = Duration::from_millis(1100);

// CompletionItemKind numeric constants matching `symbol_icons.rs`.
const KIND_METHOD: u64 = 0;
const KIND_FUNCTION: u64 = 1;
const KIND_FIELD: u64 = 3;
const KIND_VARIABLE: u64 = 4;
const KIND_CLASS: u64 = 5;
const KIND_STRUCT: u64 = 6;
const KIND_CONSTANT: u64 = 14;
const KIND_FILE: u64 = 20;

const CPP_HEADERS: &[&str] = &[
    "iostream", "queue", "stack", "vector", "string", "algorithm", "cmath", "map", "set",
    "unordered_map", "unordered_set", "list", "deque", "fstream", "sstream", "iomanip",
    "climits", "cstring", "cstdlib", "cstdio", "memory", "utility", "numeric", "functional",
    "array", "bitset", "tuple", "limits", "cctype", "ctime", "cassert", "stdexcept", "thread",
    "mutex", "chrono", "optional", "variant", "span", "ranges",
];

const CPP_KEYWORDS: &[&str] = &[
    "int", "void", "bool", "char", "double", "float", "long", "short", "unsigned", "signed",
    "auto", "const", "constexpr", "static", "struct", "class", "enum", "union", "typedef",
    "using", "namespace", "return", "if", "else", "for", "while", "do", "switch", "case",
    "default", "break", "continue", "new", "delete", "nullptr", "true", "false", "sizeof",
    "template", "typename", "public", "private", "protected", "virtual", "override", "final",
    "inline", "explicit", "friend", "operator", "this", "try", "catch", "throw", "noexcept",
    "extern", "mutable", "volatile", "goto", "static_cast", "dynamic_cast", "const_cast",
    "reinterpret_cast",
];

const CPP_STL_TYPES: &[(&str, &str)] = &[
    ("std", "C++ Standard Library namespace"),
    ("string", "std::string"),
    ("vector", "std::vector<T>"),
    ("queue", "std::queue<T>"),
    ("priority_queue", "std::priority_queue<T>"),
    ("stack", "std::stack<T>"),
    ("deque", "std::deque<T>"),
    ("list", "std::list<T>"),
    ("map", "std::map<K, V>"),
    ("set", "std::set<T>"),
    ("unordered_map", "std::unordered_map<K, V>"),
    ("unordered_set", "std::unordered_set<T>"),
    ("pair", "std::pair<T1, T2>"),
    ("tuple", "std::tuple<...>"),
    ("array", "std::array<T, N>"),
    ("unique_ptr", "std::unique_ptr<T>"),
    ("shared_ptr", "std::shared_ptr<T>"),
    ("ifstream", "std::ifstream"),
    ("ofstream", "std::ofstream"),
    ("stringstream", "std::stringstream"),
    ("size_t", "Unsigned integer size type"),
];

const CPP_STL_SYMBOLS: &[(&str, u64, &str)] = &[
    ("cout", KIND_VARIABLE, "std::ostream — standard output stream"),
    ("cin", KIND_VARIABLE, "std::istream — standard input stream"),
    ("cerr", KIND_VARIABLE, "std::ostream — standard error stream"),
    ("endl", KIND_FUNCTION, "std::endl — insert newline and flush"),
    ("NULL", KIND_CONSTANT, "Null pointer constant"),
    ("INT_MAX", KIND_CONSTANT, "Maximum value of int"),
    ("INT_MIN", KIND_CONSTANT, "Minimum value of int"),
    ("sort", KIND_FUNCTION, "std::sort(first, last)"),
    ("reverse", KIND_FUNCTION, "std::reverse(first, last)"),
    ("min", KIND_FUNCTION, "std::min(a, b)"),
    ("max", KIND_FUNCTION, "std::max(a, b)"),
    ("swap", KIND_FUNCTION, "std::swap(a, b)"),
    ("getline", KIND_FUNCTION, "std::getline(stream, str)"),
    ("make_pair", KIND_FUNCTION, "std::make_pair(first, second)"),
    ("make_unique", KIND_FUNCTION, "std::make_unique<T>(args...)"),
    ("make_shared", KIND_FUNCTION, "std::make_shared<T>(args...)"),
    ("make_index_sequence", KIND_CLASS, "std::make_index_sequence<N>"),
    ("make_integer_sequence", KIND_CLASS, "std::make_integer_sequence<T, N>"),
    ("make_signed", KIND_CLASS, "std::make_signed<T>"),
    ("make_unsigned", KIND_CLASS, "std::make_unsigned<T>"),
    ("printf", KIND_FUNCTION, "int printf(const char *format, ...)"),
    ("scanf", KIND_FUNCTION, "int scanf(const char *format, ...)"),
    ("malloc", KIND_FUNCTION, "void* malloc(size_t size)"),
    ("free", KIND_FUNCTION, "void free(void *ptr)"),
    ("sqrt", KIND_FUNCTION, "double sqrt(double x)"),
    ("pow", KIND_FUNCTION, "double pow(double base, double exp)"),
    ("abs", KIND_FUNCTION, "Absolute value"),
];

const CPP_SNIPPETS: &[(&str, &str, &str)] = &[
    (
        "main",
        "C++ Main Template",
        "#include <iostream>\nusing namespace std;\n\nint main()\n{\n\t$0\n\treturn 0;\n}",
    ),
    (
        "cout",
        "cout << ... << endl;",
        "cout << ${1:value} << endl;$0",
    ),
    (
        "coutn",
        "cout << ...; (without endl)",
        "cout << ${1:value};$0",
    ),
    (
        "cin",
        "cin >> ...;",
        "cin >> ${1:var};$0",
    ),
    (
        "for",
        "for loop (0 to n-1)",
        "for (int ${1:i} = 0; ${1:i} < ${2:n}; ${1:i}++)\n{\n\t$0\n}",
    ),
    (
        "for1",
        "for loop (1 to n)",
        "for (int ${1:i} = 1; ${1:i} <= ${2:n}; ${1:i}++)\n{\n\t$0\n}",
    ),
    (
        "forrev",
        "reverse for loop (n down to 1)",
        "for (int ${1:i} = ${2:n}; ${1:i} >= 1; ${1:i}--)\n{\n\t$0\n}",
    ),
    (
        "forr",
        "range-based for loop",
        "for (auto &${1:item} : ${2:container})\n{\n\t$0\n}",
    ),
    (
        "while",
        "while loop",
        "while (${1:condition})\n{\n\t$0\n}",
    ),
    (
        "dowhile",
        "do-while loop",
        "do\n{\n\t$0\n} while (${1:condition});",
    ),
    (
        "if",
        "if statement",
        "if (${1:condition})\n{\n\t$0\n}",
    ),
    (
        "ifelse",
        "if / else statement",
        "if (${1:condition})\n{\n\t$2\n}\nelse\n{\n\t$0\n}",
    ),
    (
        "struct",
        "struct definition",
        "struct ${1:node}\n{\n\t$0\n};",
    ),
    (
        "node",
        "linked list / graph node struct",
        "struct ${1:bloc}\n{\n\tint ${2:val};\n\t${1:bloc} *${3:svt};\n};$0",
    ),
    (
        "func",
        "function definition",
        "${1:void} ${2:name}(${3:})\n{\n\t$0\n}",
    ),
    (
        "class",
        "class definition",
        "class ${1:Name}\n{\npublic:\n\t$0\n};",
    ),
    (
        "switch",
        "switch statement",
        "switch (${1:expr})\n{\ncase ${2:value}:\n\t$0\n\tbreak;\ndefault:\n\tbreak;\n}",
    ),
    (
        "vec",
        "vector<T> declaration",
        "vector<${1:int}> ${2:v};$0",
    ),
    (
        "que",
        "queue<T> declaration",
        "queue<${1:int}> ${2:F};$0",
    ),
    (
        "stk",
        "stack<T> declaration",
        "stack<${1:int}> ${2:P};$0",
    ),
    (
        "bfs",
        "iterative BFS loop (queue)",
        "queue<int> F;\nmarque[${1:s}] = true;\nF.push(${1:s});\nwhile (!F.empty())\n{\n\tint x = F.front();\n\tF.pop();\n\t$0\n}",
    ),
    (
        "dfs",
        "iterative DFS loop (stack)",
        "stack<int> P;\nmarque[${1:s}] = true;\nP.push(${1:s});\nwhile (!P.empty())\n{\n\tint x = P.top();\n\t$0\n}",
    ),
    (
        "inc",
        "#include <header>",
        "#include <${1:iostream}>$0",
    ),
    (
        "include",
        "#include <header>",
        "#include <${1:iostream}>$0",
    ),
    (
        "using",
        "using namespace std;",
        "using namespace std;$0",
    ),
];

const PRIMITIVE_TYPES: &[&str] = &[
    "int", "float", "double", "char", "bool", "long", "short", "unsigned", "signed", "size_t",
    "int8_t", "int16_t", "int32_t", "int64_t", "uint8_t", "uint16_t", "uint32_t", "uint64_t",
];

const VALID_DIRECTIVES: &[&str] = &[
    "include", "define", "undef", "if", "ifdef", "ifndef", "elif", "else", "endif", "pragma",
    "error", "warning", "line",
];

pub(super) fn is_cpp_document(language_id: &str, path: &Path) -> bool {
    if matches!(language_id, "cpp" | "c" | "cuda-cpp" | "objective-cpp") {
        return true;
    }
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "cpp" | "cc" | "cxx" | "c++" | "hpp" | "hh" | "hxx" | "h++" | "h" | "c"
            )
        })
}

#[derive(Default)]
struct CppSymbols {
    /// struct/class name -> list of (field_name, field_type)
    structs: HashMap<String, Vec<(String, String)>>,
    /// variable name -> (base_type, is_pointer)
    variables: HashMap<String, (String, bool)>,
    /// function name -> signature detail
    functions: Vec<(String, String)>,
}

impl Workbench {
    /// Registers the built-in C/C++ completion provider with trigger characters `.`, `>`, `:`, `<`, `#`.
    pub(super) fn register_cpp_intellisense_provider(&mut self) {
        self.language_features.register(
            "$registerCompletionsProvider",
            vec![
                json!(CPP_INTELLISENSE_PROVIDER),
                json!(["cpp", "c"]),
                json!([".", ">", ":", "<", "#"]),
                json!(false),
            ],
        );
    }

    /// Provides native C/C++ completions: `#include` headers, `->`/`.` struct & STL members, `std::` symbols,
    /// C++ snippets (`main`, `for`, `struct`, ...), local file symbols, keywords, and STL types.
    pub(super) fn cpp_intellisense_completions(&self, editor: &OpenEditor, head: Position) -> Value {
        let document = editor.document();
        if !is_cpp_document(&document.language_id, &document.path) {
            return Value::Null;
        }
        let Some(line_text) = document.lines.get(head.line) else {
            return Value::Null;
        };
        let prefix: String = line_text.chars().take(head.column).collect();
        let word = document.word_at(&self.languages, head.line, head.column);
        let line_number = head.line + 1;
        let column = |chars: usize| utf16_column(line_text, chars) + 1;
        let (start, end) = word.map_or((head.column, head.column), |w| (w.start, w.end));
        let replace = json!({
            "startLineNumber": line_number,
            "startColumn": column(start),
            "endLineNumber": line_number,
            "endColumn": column(end),
        });
        let insert = json!({
            "startLineNumber": line_number,
            "startColumn": column(start),
            "endLineNumber": line_number,
            "endColumn": column(head.column),
        });
        let default_range = json!({ "insert": insert, "replace": replace });
        let mut items = Vec::new();
        let mut seen = HashSet::new();

        // 1. `#include <...` header completion (fast path: zero symbol parsing)
        let trimmed_prefix = prefix.trim_start();
        if let Some(after_inc) = trimmed_prefix.strip_prefix("#include") {
            let after_inc = after_inc.trim_start();
            if after_inc.starts_with('<') && !after_inc.contains('>') {
                for header in CPP_HEADERS {
                    items.push(json!({
                        "a": header,
                        "b": KIND_FILE,
                        "c": "C++ Standard Header",
                        "e": format!("0_{header}"),
                        "h": header,
                    }));
                }
                return json!({ "a": default_range, "b": items, "c": false });
            }
        }
        let symbols = cached_cpp_symbols(&document.uri_string(), editor.text_model().version_id, &document.lines);

        // 2. Member access completion (`obj.` or `ptr->`)
        let before_word: String = line_text.chars().take(start).collect();
        let before_trimmed = before_word.trim_end();
        if before_trimmed.ends_with("->") || before_trimmed.ends_with('.') {
            let op_len = if before_trimmed.ends_with("->") { 2 } else { 1 };
            let receiver_part = before_trimmed[..before_trimmed.len() - op_len].trim_end();
            let receiver_name = trailing_identifier(receiver_part);
            let mut matched_specific = false;
            if let Some(var_name) = receiver_name {
                if let Some((base_type, _)) = symbols.variables.get(var_name) {
                    if let Some(fields) = symbols.structs.get(base_type) {
                        matched_specific = true;
                        for (fname, ftype) in fields {
                            if seen.insert(fname.clone()) {
                                items.push(json!({
                                    "a": fname,
                                    "b": KIND_FIELD,
                                    "c": format!("{ftype}  ({base_type}::{fname})"),
                                    "e": format!("0_{fname}"),
                                    "h": fname,
                                }));
                            }
                        }
                    } else if let Some(methods) = stl_container_methods(base_type) {
                        matched_specific = true;
                        for (mname, mdetail, msnippet) in methods {
                            if seen.insert((*mname).to_string()) {
                                items.push(json!({
                                    "a": mname,
                                    "b": KIND_METHOD,
                                    "c": mdetail,
                                    "e": format!("0_{mname}"),
                                    "h": msnippet,
                                    "i": INSERT_AS_SNIPPET,
                                }));
                            }
                        }
                    }
                }
            }
            if !matched_specific {
                for (sname, fields) in &symbols.structs {
                    for (fname, ftype) in fields {
                        if seen.insert(fname.clone()) {
                            items.push(json!({
                                "a": fname,
                                "b": KIND_FIELD,
                                "c": format!("{ftype}  ({sname}::{fname})"),
                                "e": format!("1_{fname}"),
                                "h": fname,
                            }));
                        }
                    }
                }
                for (mname, mdetail, msnippet) in common_stl_methods() {
                    if seen.insert((*mname).to_string()) {
                        items.push(json!({
                            "a": mname,
                            "b": KIND_METHOD,
                            "c": mdetail,
                            "e": format!("2_{mname}"),
                            "h": msnippet,
                            "i": INSERT_AS_SNIPPET,
                        }));
                    }
                }
            }
            return json!({ "a": default_range, "b": items, "c": false });
        }

        // 3. Scope resolution (`std::`)
        if before_trimmed.ends_with("::") {
            let scope_part = before_trimmed[..before_trimmed.len() - 2].trim_end();
            if trailing_identifier(scope_part) == Some("std") {
                for (name, detail) in CPP_STL_TYPES {
                    if *name != "std" && seen.insert((*name).to_string()) {
                        items.push(json!({
                            "a": name,
                            "b": KIND_CLASS,
                            "c": detail,
                            "e": format!("0_{name}"),
                            "h": name,
                        }));
                    }
                }
                for (name, kind, detail) in CPP_STL_SYMBOLS {
                    if seen.insert((*name).to_string()) {
                        items.push(json!({
                            "a": name,
                            "b": kind,
                            "c": detail,
                            "e": format!("1_{name}"),
                            "h": name,
                        }));
                    }
                }
                return json!({ "a": default_range, "b": items, "c": false });
            }
        }

        // 4. General C++ suggestions: Snippets, local structs/functions/vars, STL, keywords
        for (label, detail, body) in CPP_SNIPPETS {
            items.push(json!({
                "a": label,
                "b": KIND_SNIPPET,
                "c": detail,
                "e": format!("0_{label}"),
                "h": body,
                "i": INSERT_AS_SNIPPET,
            }));
        }

        for sname in symbols.structs.keys() {
            if seen.insert(sname.clone()) {
                items.push(json!({
                    "a": sname,
                    "b": KIND_STRUCT,
                    "c": format!("struct {sname}"),
                    "e": format!("1_{sname}"),
                    "h": sname,
                }));
            }
        }
        for (fname, sig) in &symbols.functions {
            if seen.insert(fname.clone()) {
                items.push(json!({
                    "a": fname,
                    "b": KIND_FUNCTION,
                    "c": sig,
                    "e": format!("1_{fname}"),
                    "h": format!("{fname}($0)"),
                    "i": INSERT_AS_SNIPPET,
                }));
            }
        }
        for (vname, (vtype, is_ptr)) in &symbols.variables {
            if seen.insert(vname.clone()) {
                let type_str = if *is_ptr { format!("{vtype}*") } else { vtype.clone() };
                items.push(json!({
                    "a": vname,
                    "b": KIND_VARIABLE,
                    "c": type_str,
                    "e": format!("1_{vname}"),
                    "h": vname,
                }));
            }
        }

        for (name, detail) in CPP_STL_TYPES {
            if seen.insert((*name).to_string()) {
                items.push(json!({
                    "a": name,
                    "b": KIND_CLASS,
                    "c": detail,
                    "e": format!("2_{name}"),
                    "h": name,
                }));
            }
        }
        for (name, kind, detail) in CPP_STL_SYMBOLS {
            if seen.insert((*name).to_string()) {
                items.push(json!({
                    "a": name,
                    "b": kind,
                    "c": detail,
                    "e": format!("2_{name}"),
                    "h": name,
                }));
            }
        }
        for kw in CPP_KEYWORDS {
            if seen.insert((*kw).to_string()) {
                items.push(json!({
                    "a": kw,
                    "b": KIND_KEYWORD,
                    "c": "C++ keyword",
                    "e": format!("3_{kw}"),
                    "h": kw,
                }));
            }
        }

        json!({ "a": default_range, "b": items, "c": false })
    }

    /// Two-stage stable C/C++ diagnostics:
    /// 1) Fast (<1ms) in-memory Rust analyzer after 220ms on a background thread (zero process spawn).
    /// 2) Single-flight `g++ -fsyntax-only` deep check on the active C/C++ editor only after 1.1s idle,
    ///    preventing overlapping compiler processes, CPU spikes, or stale marker overwrites.
    pub(crate) fn schedule_cpp_diagnostics(&mut self, cx: &mut Context<Self>) {
        self.cpp_diagnostics_render = Some(cx.spawn(async move |workbench, cx| {
            cx.background_executor().timer(CPP_DIAGNOSTICS_DELAY).await;
            let snapshot = workbench
                .update(cx, |workbench, cx| workbench.snapshot_dirty_cpp_editors(cx))
                .ok();
            let Some(jobs) = snapshot else {
                return;
            };
            if !jobs.is_empty() {
                let fast_analyzed = cx
                    .background_executor()
                    .spawn(async move {
                        jobs.into_iter()
                            .map(|(uri_string, uri, version, _path, lines)| {
                                let markers = analyze_cpp_diagnostics(&lines);
                                (uri_string, uri, version, markers)
                            })
                            .collect::<Vec<_>>()
                    })
                    .await;
                let _ = workbench.update(cx, |workbench, cx| {
                    for (uri_string, uri, version, markers) in fast_analyzed {
                        workbench.cpp_diagnostics_versions.insert(uri_string, version);
                        workbench.change_workbench_markers(CPP_DIAGNOSTICS_OWNER, uri, &markers, cx);
                    }
                });
            }

            // Stage 2: wait until typing pauses completely, then run at most ONE `g++` check on the active editor
            // (skipping if this exact `(uri_string, version)` was already checked by the compiler).
            cx.background_executor().timer(CPP_COMPILER_IDLE_DELAY).await;
            let active_job = workbench
                .update(cx, |workbench, _| workbench.snapshot_active_cpp_editor())
                .ok()
                .flatten();
            let Some((uri_string, uri, version, path, lines)) = active_job else {
                return;
            };
            if compiler_version_matches(&uri_string, version) || lines.len() > 4000 {
                return;
            }
            let compiler_result = cx
                .background_executor()
                .spawn(async move { analyze_cpp_with_compiler(&lines, &path) })
                .await;
            let Some(markers) = compiler_result else {
                return;
            };
            record_compiler_version(&uri_string, version);
            let _ = workbench.update(cx, |workbench, cx| {
                // Only apply if the active document is still at the exact same version.
                let still_current = workbench.editors.active().is_some_and(|editor| {
                    let doc = editor.document();
                    doc.uri_string() == uri_string && editor.text_model().version_id == version
                });
                if still_current {
                    workbench.change_workbench_markers(CPP_DIAGNOSTICS_OWNER, uri, &markers, cx);
                }
            });
        }));
    }

    fn snapshot_active_cpp_editor(&self) -> Option<(String, Value, u32, std::path::PathBuf, Vec<String>)> {
        let editor = self.editors.active()?;
        let document = editor.document();
        if !is_cpp_document(&document.language_id, &document.path) || document.lines.len() > 4000 {
            return None;
        }
        let uri_string = document.uri_string();
        let version = editor.text_model().version_id;
        if compiler_version_matches(&uri_string, version) {
            return None;
        }
        Some((
            uri_string,
            document.uri(),
            version,
            document.path.clone(),
            document.lines.clone(),
        ))
    }

    fn snapshot_dirty_cpp_editors(&mut self, cx: &mut Context<Self>) -> Vec<(String, Value, u32, std::path::PathBuf, Vec<String>)> {
        let mut open = std::collections::HashSet::new();
        let mut jobs = Vec::new();
        for editor in &self.editors.editors {
            let document = editor.document();
            if !is_cpp_document(&document.language_id, &document.path) {
                continue;
            }
            let uri_string = document.uri_string();
            let version = editor.text_model().version_id;
            open.insert(uri_string.clone());
            if self.cpp_diagnostics_versions.get(&uri_string).copied() == Some(version) {
                continue;
            }
            jobs.push((uri_string, document.uri(), version, document.path.clone(), document.lines.clone()));
        }
        self.cpp_diagnostics_versions.retain(|uri, _| open.contains(uri));
        let stale: Vec<String> = self
            .diagnostics
            .service
            .read(ReadOptions { owner: Some(CPP_DIAGNOSTICS_OWNER), ..Default::default() })
            .iter()
            .map(|marker| marker.resource.clone())
            .filter(|resource| !open.contains(resource))
            .collect();
        for resource in stale {
            self.remove_workbench_markers(CPP_DIAGNOSTICS_OWNER, &resource, cx);
        }
        jobs
    }
}

fn trailing_identifier(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
        start -= 1;
    }
    if start < end && (bytes[start].is_ascii_alphabetic() || bytes[start] == b'_') {
        Some(&text[start..end])
    } else {
        None
    }
}

fn stl_container_methods(container: &str) -> Option<&'static [(&'static str, &'static str, &'static str)]> {
    match container {
        "vector" | "deque" => Some(&[
            ("push_back", "void push_back(const T& val)", "push_back($1)"),
            ("pop_back", "void pop_back()", "pop_back()"),
            ("size", "size_t size() const", "size()"),
            ("empty", "bool empty() const", "empty()"),
            ("front", "T& front()", "front()"),
            ("back", "T& back()", "back()"),
            ("clear", "void clear()", "clear()"),
            ("begin", "iterator begin()", "begin()"),
            ("end", "iterator end()", "end()"),
            ("resize", "void resize(size_t n)", "resize($1)"),
            ("at", "T& at(size_t pos)", "at($1)"),
            ("erase", "iterator erase(iterator pos)", "erase($1)"),
            ("insert", "iterator insert(iterator pos, const T& val)", "insert($1, $2)"),
        ]),
        "queue" => Some(&[
            ("push", "void push(const T& val)", "push($1)"),
            ("pop", "void pop()", "pop()"),
            ("front", "T& front()", "front()"),
            ("back", "T& back()", "back()"),
            ("empty", "bool empty() const", "empty()"),
            ("size", "size_t size() const", "size()"),
        ]),
        "stack" | "priority_queue" => Some(&[
            ("push", "void push(const T& val)", "push($1)"),
            ("pop", "void pop()", "pop()"),
            ("top", "T& top()", "top()"),
            ("empty", "bool empty() const", "empty()"),
            ("size", "size_t size() const", "size()"),
        ]),
        "string" => Some(&[
            ("length", "size_t length() const", "length()"),
            ("size", "size_t size() const", "size()"),
            ("empty", "bool empty() const", "empty()"),
            ("substr", "string substr(size_t pos, size_t len)", "substr($1, $2)"),
            ("find", "size_t find(const string& str)", "find($1)"),
            ("push_back", "void push_back(char c)", "push_back($1)"),
            ("append", "string& append(const string& str)", "append($1)"),
            ("clear", "void clear()", "clear()"),
            ("c_str", "const char* c_str() const", "c_str()"),
        ]),
        "map" | "unordered_map" | "set" | "unordered_set" => Some(&[
            ("insert", "insert(value)", "insert($1)"),
            ("erase", "erase(key)", "erase($1)"),
            ("find", "iterator find(const Key& key)", "find($1)"),
            ("count", "size_t count(const Key& key) const", "count($1)"),
            ("empty", "bool empty() const", "empty()"),
            ("size", "size_t size() const", "size()"),
            ("clear", "void clear()", "clear()"),
            ("begin", "iterator begin()", "begin()"),
            ("end", "iterator end()", "end()"),
        ]),
        "pair" => Some(&[
            ("first", "T1 first", "first"),
            ("second", "T2 second", "second"),
        ]),
        _ => None,
    }
}

fn common_stl_methods() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        ("push", "void push(const T& val)", "push($1)"),
        ("pop", "void pop()", "pop()"),
        ("front", "T& front()", "front()"),
        ("back", "T& back()", "back()"),
        ("top", "T& top()", "top()"),
        ("push_back", "void push_back(const T& val)", "push_back($1)"),
        ("pop_back", "void pop_back()", "pop_back()"),
        ("size", "size_t size() const", "size()"),
        ("empty", "bool empty() const", "empty()"),
        ("length", "size_t length() const", "length()"),
        ("begin", "iterator begin()", "begin()"),
        ("end", "iterator end()", "end()"),
        ("clear", "void clear()", "clear()"),
        ("first", "T1 first", "first"),
        ("second", "T2 second", "second"),
    ]
}

fn is_ident_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn strip_comments_and_strings(line: &str, in_block_comment: &mut bool) -> String {
    let mut out = String::with_capacity(line.len());
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut in_string = false;
    let mut in_char = false;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if *in_block_comment {
            if c == '*' && next == Some('/') {
                *in_block_comment = false;
                out.push(' ');
                out.push(' ');
                i += 2;
            } else {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if in_string {
            out.push(' ');
            if c == '\\' && next.is_some() {
                out.push(' ');
                i += 2;
            } else {
                if c == '"' {
                    in_string = false;
                }
                i += 1;
            }
            continue;
        }
        if in_char {
            out.push(' ');
            if c == '\\' && next.is_some() {
                out.push(' ');
                i += 2;
            } else {
                if c == '\'' {
                    in_char = false;
                }
                i += 1;
            }
            continue;
        }
        if c == '/' && next == Some('/') {
            break;
        }
        if c == '/' && next == Some('*') {
            *in_block_comment = true;
            out.push(' ');
            out.push(' ');
            i += 2;
            continue;
        }
        if c == '"' {
            in_string = true;
            out.push('"');
            i += 1;
            continue;
        }
        if c == '\'' {
            in_char = true;
            out.push('\'');
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn cached_cpp_symbols(uri: &str, version: u32, lines: &[String]) -> std::sync::Arc<CppSymbols> {
    static SYMBOL_CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<String, (u32, std::sync::Arc<CppSymbols>)>>,
    > = std::sync::OnceLock::new();
    let cache = SYMBOL_CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some((cached_ver, symbols)) = map.get(uri) {
            if *cached_ver == version {
                return std::sync::Arc::clone(symbols);
            }
        }
    }
    let parsed = std::sync::Arc::new(parse_cpp_symbols(lines));
    if let Ok(mut map) = cache.lock() {
        if map.len() > 64 {
            map.clear();
        }
        map.insert(uri.to_string(), (version, std::sync::Arc::clone(&parsed)));
    }
    parsed
}

fn parse_cpp_symbols(lines: &[String]) -> CppSymbols {
    let mut symbols = CppSymbols::default();
    let mut in_block = false;
    let mut current_struct: Option<(String, i32)> = None;
    let mut brace_depth: i32 = 0;

    for raw_line in lines {
        let clean = strip_comments_and_strings(raw_line, &mut in_block);
        let trimmed = clean.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // Detect `struct Name` or `class Name`
        if let Some(rest) = trimmed.strip_prefix("struct ").or_else(|| trimmed.strip_prefix("class ")) {
            let name: String = rest.trim_start().chars().take_while(|c| is_ident_char(*c)).collect();
            if !name.is_empty() && !trimmed.ends_with(';') {
                symbols.structs.entry(name.clone()).or_default();
                current_struct = Some((name, brace_depth));
            }
        }

        // Inside a struct/class body, capture member fields including arrays (`int Tete[maxNoeuds + 1];`)
        // and comma-separated declarations (`int N, M;`).
        if let Some((ref sname, start_depth)) = current_struct {
            if brace_depth > start_depth && trimmed.ends_with(';') && !trimmed.contains('(') {
                let stmt = trimmed.trim_end_matches(';').trim();
                let mut parts = stmt.split(',');
                if let Some(first_part) = parts.next() {
                    let first_clean = strip_array_and_init(first_part);
                    if let Some((ftype, fname)) = parse_decl_type_and_name(&first_clean) {
                        symbols.structs.entry(sname.clone()).or_default().push((fname, ftype.clone()));
                        for extra in parts {
                            let extra_clean = strip_array_and_init(extra);
                            let extra_name = extra_clean.trim_start_matches(['*', '&', ' ', '\t']).trim();
                            if !extra_name.is_empty() && extra_name.chars().all(is_ident_char) {
                                symbols.structs.entry(sname.clone()).or_default().push((extra_name.to_string(), ftype.clone()));
                            }
                        }
                    }
                }
            }
        } else {
            // Detect function definitions & parameters, e.g. `node *createnode(int val)` or `void inserare(node *&rasine, int val)`
            if let Some(open_paren) = trimmed.find('(') {
                if let Some(close_paren) = trimmed.rfind(')') {
                    let before_paren = trimmed[..open_paren].trim();
                    let params = trimmed[open_paren + 1..close_paren].trim();
                    if let Some((ret_type, fn_name)) = parse_decl_type_and_name(before_paren) {
                        if !matches!(
                            fn_name.as_str(),
                            "if" | "for" | "while" | "switch" | "catch" | "return" | "sizeof"
                        ) && !ret_type.is_empty()
                        {
                            symbols.functions.push((fn_name, format!("{ret_type} ({params})")));
                            // Extract parameters as variables
                            for param in params.split(',') {
                                let param = param.split('=').next().unwrap_or(param).trim();
                                if let Some((ptype, pname)) = parse_decl_type_and_name(param) {
                                    let is_ptr = is_pointer_type(&ptype);
                                    let base = clean_base_type(&ptype);
                                    symbols.variables.insert(pname, (base, is_ptr));
                                }
                            }
                        }
                    }
                }
            }

            // Detect local/global variable declarations: `node *n = new node;`, `int N, M;`, `int Tete[100];`
            if trimmed.ends_with(';') && !trimmed.starts_with("return") && !trimmed.starts_with("using") {
                let stmt = trimmed.trim_end_matches(';').trim();
                if !stmt.contains('(') && !stmt.contains("<<") && !stmt.contains(">>") && !stmt.contains("->") && !stmt.contains('.') {
                    let mut parts = stmt.split(',');
                    if let Some(first_part) = parts.next() {
                        let first_clean = strip_array_and_init(first_part);
                        if let Some((vtype, vname)) = parse_decl_type_and_name(&first_clean) {
                            let is_ptr = is_pointer_type(&vtype);
                            let base = clean_base_type(&vtype);
                            if !matches!(base.as_str(), "return" | "delete" | "throw" | "case" | "else") {
                                symbols.variables.insert(vname, (base.clone(), is_ptr));
                                for extra in parts {
                                    let extra_clean = strip_array_and_init(extra);
                                    let extra_ptr = extra_clean.contains('*');
                                    let extra_name = extra_clean.trim_start_matches(['*', '&', ' ', '\t']).trim();
                                    if !extra_name.is_empty() && extra_name.chars().all(is_ident_char) {
                                        symbols.variables.insert(extra_name.to_string(), (base.clone(), extra_ptr));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        for ch in clean.chars() {
            match ch {
                '{' => brace_depth += 1,
                '}' => {
                    brace_depth -= 1;
                    if let Some((_, start_depth)) = current_struct {
                        if brace_depth <= start_depth {
                            current_struct = None;
                        }
                    }
                }
                _ => {}
            }
        }
    }
    symbols
}

fn strip_array_and_init(decl: &str) -> String {
    let no_init = decl.split('=').next().unwrap_or(decl).trim();
    no_init.split('[').next().unwrap_or(no_init).trim().to_string()
}

fn is_pointer_type(raw: &str) -> bool {
    let mut depth = 0usize;
    for ch in raw.chars() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            '*' if depth == 0 => return true,
            _ => {}
        }
    }
    false
}

fn clean_base_type(raw: &str) -> String {
    let stripped = raw
        .replace("const ", "")
        .replace("static ", "")
        .replace("std::", "")
        .replace('*', "")
        .replace('&', "");
    stripped.split('<').next().unwrap_or("").trim().to_string()
}

fn parse_decl_type_and_name(decl: &str) -> Option<(String, String)> {
    let decl = decl.trim();
    if decl.is_empty() {
        return None;
    }
    let end = decl.len();
    let mut name_start = end;
    let bytes = decl.as_bytes();
    while name_start > 0 && (bytes[name_start - 1].is_ascii_alphanumeric() || bytes[name_start - 1] == b'_') {
        name_start -= 1;
    }
    if name_start == end || name_start == 0 {
        return None;
    }
    let name = &decl[name_start..end];
    if !name.as_bytes()[0].is_ascii_alphabetic() && name.as_bytes()[0] != b'_' {
        return None;
    }
    let ty = decl[..name_start].trim();
    if ty.is_empty() {
        return None;
    }
    // Type must start with an identifier character (not an operator)
    let first = ty.as_bytes()[0];
    if !first.is_ascii_alphabetic() && first != b'_' {
        return None;
    }
    Some((ty.to_string(), name.to_string()))
}

fn make_marker(severity: u8, line: usize, start_col: usize, end_col: usize, message: &str) -> Value {
    json!({
        "severity": severity,
        "source": "C/C++",
        "startLineNumber": line,
        "startColumn": start_col.max(1),
        "endLineNumber": line,
        "endColumn": end_col.max(start_col + 1),
        "message": message,
    })
}

/// Real-time C/C++ diagnostic analyzer producing VS Code-style red error squiggles & warnings.
/// Runs real `g++`/`gcc -fsyntax-only` silently in the background via stdin so real C/C++ compiler
/// errors and warnings appear immediately while typing (before clicking Run). Returns `None` if no
/// compiler is found in PATH, allowing seamless fallback to `analyze_cpp_diagnostics`.
fn compiler_version_cache() -> &'static std::sync::Mutex<std::collections::HashMap<String, u32>> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, u32>>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn compiler_version_matches(uri: &str, version: u32) -> bool {
    compiler_version_cache()
        .lock()
        .ok()
        .and_then(|map| map.get(uri).copied())
        == Some(version)
}

fn record_compiler_version(uri: &str, version: u32) {
    if let Ok(mut map) = compiler_version_cache().lock() {
        if map.len() > 128 {
            map.clear();
        }
        map.insert(uri.to_string(), version);
    }
}

fn analyze_cpp_with_compiler(lines: &[String], path: &Path) -> Option<Vec<Value>> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};

    static COMPILER_BUSY: AtomicBool = AtomicBool::new(false);
    struct BusyGuard;
    impl Drop for BusyGuard {
        fn drop(&mut self) {
            COMPILER_BUSY.store(false, Ordering::Release);
        }
    }
    if COMPILER_BUSY
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return None;
    }
    let _busy_guard = BusyGuard;

    let is_c = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("c"));
    let compiler = if is_c { "gcc" } else { "g++" };

    let mut cmd = Command::new(compiler);
    if !is_c {
        cmd.arg("-std=c++17");
    }
    cmd.args([
        "-fsyntax-only",
        "-Wall",
        "-Wno-unused-variable",
        "-Wno-unused-parameter",
        "-fdiagnostics-color=never",
        "-fno-diagnostics-show-caret",
        "-x",
        if is_c { "c" } else { "c++" },
    ]);
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        cmd.arg("-I").arg(parent);
    }
    cmd.arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: prevents a black console window from flashing while typing.
        cmd.creation_flags(0x0800_0000);
    }

    let mut child = cmd.spawn().ok()?;
    let stderr_handle = child.stderr.take().map(|mut err| {
        std::thread::spawn(move || {
            use std::io::Read;
            let mut buf = Vec::new();
            let _ = err.read_to_end(&mut buf);
            buf
        })
    });
    if let Some(mut stdin) = child.stdin.take() {
        let source = lines.join("\n");
        let _ = stdin.write_all(source.as_bytes());
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(4);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let stderr_bytes = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    let stderr = String::from_utf8_lossy(&stderr_bytes);

    let mut markers = Vec::new();
    let mut seen: HashSet<(usize, usize, String)> = HashSet::new();

    for diag_line in stderr.lines() {
        let Some(rest) = diag_line.strip_prefix("<stdin>:") else {
            continue;
        };
        let mut parts = rest.splitn(4, ':');
        let Some(line_no) = parts.next().and_then(|s| s.trim().parse::<usize>().ok()) else {
            continue;
        };
        let Some(col_no) = parts.next().and_then(|s| s.trim().parse::<usize>().ok()) else {
            continue;
        };
        let Some(kind_raw) = parts.next() else {
            continue;
        };
        let Some(msg_raw) = parts.next() else {
            continue;
        };

        let kind = kind_raw.trim();
        let severity = match kind {
            "error" | "fatal error" => ERROR,
            "warning" => WARNING,
            _ => continue,
        };
        let message = msg_raw.trim();
        if message.is_empty() || !seen.insert((line_no, col_no, message.to_string())) {
            continue;
        }

        let start_col = col_no.max(1);
        let end_col = lines
            .get(line_no.saturating_sub(1))
            .map(|src_line| {
                let chars: Vec<char> = src_line.chars().collect();
                let idx = start_col.saturating_sub(1).min(chars.len());
                let mut end = idx;
                while end < chars.len() && is_ident_char(chars[end]) {
                    end += 1;
                }
                if end == idx {
                    (start_col + 1).min(chars.len().saturating_add(1))
                } else {
                    end + 1
                }
            })
            .unwrap_or(start_col + 1)
            .max(start_col + 1);

        markers.push(make_marker(severity, line_no, start_col, end_col, message));
    }

    Some(markers)
}

pub(crate) fn analyze_cpp_diagnostics(lines: &[String]) -> Vec<Value> {
    let mut markers = Vec::new();
    let symbols = parse_cpp_symbols(lines);
    let mut seen_includes: HashSet<String> = HashSet::new();
    let mut bracket_stack: Vec<(char, usize, usize)> = Vec::new();
    let mut in_block_comment = false;
    let mut block_comment_start: Option<(usize, usize)> = None;
    // Track struct/class opening braces to check for missing `;` after closing `}`
    let mut struct_brace_depths: Vec<usize> = Vec::new();
    let mut pending_struct = false;

    // Precompute next non-empty, non-comment line in O(N) to avoid O(N^2) scans on large files.
    let mut next_non_empty_table: Vec<Option<&str>> = vec![None; lines.len()];
    let mut next_seen: Option<&str> = None;
    for i in (0..lines.len()).rev() {
        next_non_empty_table[i] = next_seen;
        let t = lines[i].trim();
        if !t.is_empty() && !t.starts_with("//") {
            next_seen = Some(t);
        }
    }

    for (idx, raw_line) in lines.iter().enumerate() {
        let line_no = idx + 1;

        // 1. Check unclosed string / char literals & block comment tracking
        let chars: Vec<char> = raw_line.chars().collect();
        let mut i = 0;
        let mut in_str = false;
        let mut str_start = 0usize;
        let mut in_chr = false;
        let mut chr_start = 0usize;
        let mut clean = String::with_capacity(raw_line.len());

        while i < chars.len() {
            let c = chars[i];
            let next = chars.get(i + 1).copied();
            if in_block_comment {
                if c == '*' && next == Some('/') {
                    in_block_comment = false;
                    block_comment_start = None;
                    clean.push(' ');
                    clean.push(' ');
                    i += 2;
                } else {
                    clean.push(' ');
                    i += 1;
                }
                continue;
            }
            if in_str {
                clean.push(' ');
                if c == '\\' && next.is_some() {
                    clean.push(' ');
                    i += 2;
                } else {
                    if c == '"' {
                        in_str = false;
                    }
                    i += 1;
                }
                continue;
            }
            if in_chr {
                clean.push(' ');
                if c == '\\' && next.is_some() {
                    clean.push(' ');
                    i += 2;
                } else {
                    if c == '\'' {
                        in_chr = false;
                    }
                    i += 1;
                }
                continue;
            }
            if c == '/' && next == Some('/') {
                break;
            }
            if c == '/' && next == Some('*') {
                in_block_comment = true;
                block_comment_start = Some((line_no, i + 1));
                clean.push(' ');
                clean.push(' ');
                i += 2;
                continue;
            }
            if c == '"' {
                in_str = true;
                str_start = i + 1;
                clean.push('"');
                i += 1;
                continue;
            }
            if c == '\'' {
                in_chr = true;
                chr_start = i + 1;
                clean.push('\'');
                i += 1;
                continue;
            }
            clean.push(c);
            i += 1;
        }

        if in_str {
            markers.push(make_marker(
                ERROR,
                line_no,
                str_start,
                chars.len() + 1,
                "Missing terminating '\"' character",
            ));
        }
        if in_chr {
            markers.push(make_marker(
                ERROR,
                line_no,
                chr_start,
                chars.len() + 1,
                "Missing terminating ''' character",
            ));
        }

        let trimmed = clean.trim();
        let leading_ws = clean.len() - clean.trim_start().len();

        // 2. Preprocessor checks (`#include` duplicates, invalid directives)
        if let Some(after_hash) = trimmed.strip_prefix('#') {
            let dir_trimmed = after_hash.trim_start();
            let directive: String = dir_trimmed.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
            if !directive.is_empty() && !VALID_DIRECTIVES.contains(&directive.as_str()) {
                markers.push(make_marker(
                    ERROR,
                    line_no,
                    leading_ws + 1,
                    leading_ws + trimmed.len() + 1,
                    &format!("Invalid preprocessing directive '#{directive}'"),
                ));
            } else if directive == "include" {
                let raw_trimmed = raw_line.trim();
                let arg = raw_trimmed
                    .strip_prefix('#')
                    .unwrap_or("")
                    .trim_start()
                    .strip_prefix("include")
                    .unwrap_or("")
                    .trim();
                let valid_angle = arg.starts_with('<') && arg.ends_with('>') && arg.len() > 2;
                let valid_quote = arg.starts_with('"') && arg.ends_with('"') && arg.len() > 2;
                if !valid_angle && !valid_quote {
                    markers.push(make_marker(
                        ERROR,
                        line_no,
                        leading_ws + 1,
                        raw_line.chars().count() + 1,
                        "Expected \"FILENAME\" or <FILENAME> after #include",
                    ));
                } else if !seen_includes.insert(arg.to_string()) {
                    markers.push(make_marker(
                        WARNING,
                        line_no,
                        leading_ws + 1,
                        raw_line.chars().count() + 1,
                        "Include is duplicated",
                    ));
                }
            }
            continue;
        }

        if trimmed.is_empty() {
            continue;
        }

        // Track `struct`/`class` headers so we verify closing `};`
        if (trimmed.starts_with("struct ") || trimmed.starts_with("class ")) && !trimmed.ends_with(';') {
            pending_struct = true;
        }

        // 3. Bracket matching `()`, `{}`, `[]`
        for (col_idx, ch) in clean.chars().enumerate() {
            let col = col_idx + 1;
            match ch {
                '(' | '{' | '[' => {
                    if ch == '{' && pending_struct {
                        struct_brace_depths.push(bracket_stack.len());
                        pending_struct = false;
                    }
                    bracket_stack.push((ch, line_no, col));
                }
                ')' | '}' | ']' => {
                    let expected_open = match ch {
                        ')' => '(',
                        '}' => '{',
                        ']' => '[',
                        _ => unreachable!(),
                    };
                    if let Some(&(open_ch, _, _)) = bracket_stack.last() {
                        if open_ch == expected_open {
                            bracket_stack.pop();
                            if ch == '}' && struct_brace_depths.last() == Some(&bracket_stack.len()) {
                                struct_brace_depths.pop();
                                let after_brace = clean[col_idx + 1..].trim();
                                if !after_brace.contains(';') {
                                    markers.push(make_marker(
                                        ERROR,
                                        line_no,
                                        col,
                                        col + 1,
                                        "Expected ';' after struct/class definition",
                                    ));
                                }
                            }
                        } else {
                            markers.push(make_marker(
                                ERROR,
                                line_no,
                                col,
                                col + 1,
                                &format!("Unexpected '{ch}' — does not match opening '{open_ch}'"),
                            ));
                        }
                    } else {
                        markers.push(make_marker(
                            ERROR,
                            line_no,
                            col,
                            col + 1,
                            &format!("Unexpected closing '{ch}'"),
                        ));
                    }
                }
                _ => {}
            }
        }

        // 4. Member access checks (`val.ckv` on primitive `int`, unknown struct field `n->xyz`, `.` on pointer)
        check_member_access(&clean, line_no, &symbols, &mut markers);

        // 5. Missing semicolon check on statements (O(1) lookup from precomputed table)
        let next_non_empty = next_non_empty_table[idx];
        if needs_semicolon(trimmed, next_non_empty) {
            let end_col = leading_ws + trimmed.chars().count() + 1;
            let start_col = end_col.saturating_sub(1).max(leading_ws + 1);
            markers.push(make_marker(ERROR, line_no, start_col, end_col, "Expected ';'"));
        }
    }

    if let Some((start_line, start_col)) = block_comment_start {
        markers.push(make_marker(ERROR, start_line, start_col, start_col + 2, "Unterminated '/*' comment"));
    }

    for (open_ch, open_line, open_col) in bracket_stack {
        let closing = match open_ch {
            '(' => ')',
            '{' => '}',
            '[' => ']',
            _ => '}',
        };
        markers.push(make_marker(
            ERROR,
            open_line,
            open_col,
            open_col + 1,
            &format!("Unclosed '{open_ch}' — expected matching '{closing}'"),
        ));
    }

    markers
}

fn check_member_access(clean: &str, line_no: usize, symbols: &CppSymbols, markers: &mut Vec<Value>) {
    let bytes = clean.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let is_arrow = i + 1 < bytes.len() && bytes[i] == b'-' && bytes[i + 1] == b'>';
        let is_dot = bytes[i] == b'.' && !(i > 0 && bytes[i - 1].is_ascii_digit()) && !(i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit());
        if !is_arrow && !is_dot {
            i += 1;
            continue;
        }
        let op_len = if is_arrow { 2 } else { 1 };
        let Some(lhs) = trailing_identifier(&clean[..i]) else {
            i += op_len;
            continue;
        };
        let mut r_start = i + op_len;
        while r_start < bytes.len() && bytes[r_start].is_ascii_whitespace() {
            r_start += 1;
        }
        let mut r_end = r_start;
        while r_end < bytes.len() && (bytes[r_end].is_ascii_alphanumeric() || bytes[r_end] == b'_') {
            r_end += 1;
        }
        let member = &clean[r_start..r_end];
        if !member.is_empty() {
            if let Some((base_type, is_ptr)) = symbols.variables.get(lhs) {
                if PRIMITIVE_TYPES.contains(&base_type.as_str()) && !*is_ptr {
                    let err_start = i.saturating_sub(lhs.len()) + 1;
                    markers.push(make_marker(
                        ERROR,
                        line_no,
                        err_start,
                        r_end + 1,
                        &format!("Member reference base type '{base_type}' is not a structure or union"),
                    ));
                } else if *is_ptr && is_dot {
                    markers.push(make_marker(
                        ERROR,
                        line_no,
                        i + 1,
                        i + 2,
                        &format!("Member reference type '{base_type}*' is a pointer; did you mean to use '->'?"),
                    ));
                } else if let Some(fields) = symbols.structs.get(base_type) {
                    if !fields.iter().any(|(f, _)| f == member) {
                        markers.push(make_marker(
                            ERROR,
                            line_no,
                            r_start + 1,
                            r_end + 1,
                            &format!("No member named '{member}' in 'struct {base_type}'"),
                        ));
                    }
                }
            }
        }
        i = r_end.max(i + op_len);
    }
}

fn needs_semicolon(trimmed: &str, next_non_empty: Option<&str>) -> bool {
    if trimmed.is_empty()
        || trimmed.starts_with('#')
        || trimmed.ends_with(';')
        || trimmed.ends_with('{')
        || trimmed.ends_with('}')
        || trimmed.ends_with(',')
        || trimmed.ends_with(':')
        || trimmed.ends_with('\\')
    {
        return false;
    }
    // Continuation operators at end of line
    for suffix in ["+", "-", "*", "/", "%", "=", "<", ">", "&", "|", "^", "?", "->", ".", "("] {
        if trimmed.ends_with(suffix) {
            return false;
        }
    }
    // Next line starts with `{` (function header, struct/class header, control statement)
    if next_non_empty.is_some_and(|next| next.starts_with('{')) {
        return false;
    }
    // Control flow headers or declarations that don't take a semicolon
    for kw in [
        "if", "else", "for", "while", "switch", "do", "try", "catch", "struct", "class", "enum",
        "namespace", "template", "public", "private", "protected",
    ] {
        if trimmed == kw
            || trimmed.strip_prefix(kw).is_some_and(|rest| {
                matches!(rest.as_bytes().first(), Some(b' ' | b'(' | b'\t' | b'<'))
            })
        {
            return false;
        }
    }
    // Function definition header on its own line (ends with `)` and has type + name)
    if trimmed.ends_with(')') && trimmed.contains('(') {
        if let Some(open) = trimmed.find('(') {
            let before = trimmed[..open].trim();
            if parse_decl_type_and_name(before).is_some()
                && !before.starts_with("return")
                && !before.contains('=')
                && !before.contains("<<")
                && !before.contains(">>")
            {
                return false;
            }
        }
    }
    // Unbalanced parentheses on this line (multi-line expression)
    let opens = trimmed.chars().filter(|&c| c == '(').count();
    let closes = trimmed.chars().filter(|&c| c == ')').count();
    if opens != closes {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_duplicate_include_and_syntax_errors() {
        let lines: Vec<String> = [
            "#include <iostream>",
            "#include <iostream>",
            "using namespace std;",
            "struct node { int val; node *g; node *d; };",
            "node *createnode(int val)",
            "{",
            "    node *n = new node;",
            "    n->val = val.ckv",
            "    n->missing = NULL;",
            "    return n;",
            "}",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();

        let markers = analyze_cpp_diagnostics(&lines);
        assert!(markers.iter().any(|m| m["message"] == "Include is duplicated" && m["startLineNumber"] == 2));
        assert!(markers.iter().any(|m| m["message"].as_str().unwrap_or("").contains("not a structure") && m["startLineNumber"] == 8));
        assert!(markers.iter().any(|m| m["message"] == "Expected ';'" && m["startLineNumber"] == 8));
        assert!(markers.iter().any(|m| m["message"].as_str().unwrap_or("").contains("No member named 'missing'") && m["startLineNumber"] == 9));
    }

    #[test]
    fn valid_cpp_code_produces_zero_errors() {
        let lines: Vec<String> = [
            "#include <iostream>",
            "#include <queue>",
            "using namespace std;",
            "struct node",
            "{",
            "    int val;",
            "    node *g;",
            "    node *d;",
            "};",
            "node *createnode(int val)",
            "{",
            "    node *n = new node;",
            "    n->val = val;",
            "    n->d = NULL;",
            "    n->g = NULL;",
            "    return n;",
            "}",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();

        let markers = analyze_cpp_diagnostics(&lines);
        assert!(markers.is_empty(), "expected no markers, got: {markers:?}");
    }
}
