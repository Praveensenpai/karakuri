use std::path::Path;

use crate::domain::digest::ModuleDigest;
use crate::domain::ModuleRole;

/// Lightweight line-based symbol extractor for Kotlin, Java, TypeScript, JavaScript, and C++.
pub struct PolyglotAnalyzer;

impl PolyglotAnalyzer {
    /// Extracts imports, type declarations, and function signatures from a source file.
    pub fn extract_digest(path: &Path, content: &str, ext: &str) -> ModuleDigest {
        let relative_path = path.to_path_buf();
        let role = ModuleRole::infer_from_path(&path.to_string_lossy());
        let lines = content.lines().count();
        let mut types = Vec::new();
        let mut functions = Vec::new();
        let mut imports = Vec::new();

        for raw in content.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("//") || line.starts_with('*') {
                continue;
            }
            match ext {
                "kt" | "kts" => scan_kotlin_line(line, &mut types, &mut functions, &mut imports),
                "java" => scan_java_line(line, &mut types, &mut functions, &mut imports),
                "ts" | "tsx" | "js" | "jsx" => {
                    scan_ts_line(line, &mut types, &mut functions, &mut imports)
                }
                "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" | "h" => {
                    scan_cpp_line(line, &mut types, &mut functions, &mut imports)
                }
                _ => {}
            }
        }

        let responsibility = format!(
            "Core {} logic in {}",
            role.as_str(),
            relative_path.display()
        );
        ModuleDigest {
            relative_path,
            role,
            lines,
            responsibility,
            types,
            functions,
            imports,
        }
    }
}

fn strip_modifiers<'a>(mut line: &'a str, mods: &[&str]) -> &'a str {
    while let Some(rest) = mods
        .iter()
        .find_map(|m| line.strip_prefix(m).and_then(|r| r.strip_prefix(' ')))
    {
        line = rest.trim_start();
    }
    line
}

fn scan_kotlin_line(
    line: &str,
    types: &mut Vec<String>,
    functions: &mut Vec<String>,
    imports: &mut Vec<String>,
) {
    if line.starts_with("import ") {
        imports.push(line.to_string());
        return;
    }
    let body = strip_modifiers(
        line,
        &[
            "public",
            "internal",
            "private",
            "protected",
            "open",
            "abstract",
            "override",
            "inline",
            "suspend",
            "operator",
            "infix",
            "tailrec",
            "data",
            "sealed",
            "enum",
            "value",
            "annotation",
            "companion",
        ],
    );
    if is_prefixed_word(body, &["class", "interface", "object"]) {
        types.push(clean_header(line));
    } else if body.starts_with("fun ") && !line.starts_with("private ") {
        functions.push(clean_header(line));
    }
}

fn scan_java_line(
    line: &str,
    types: &mut Vec<String>,
    functions: &mut Vec<String>,
    imports: &mut Vec<String>,
) {
    if line.starts_with("import ") {
        imports.push(line.trim_end_matches(';').to_string());
        return;
    }
    let body = strip_modifiers(
        line,
        &[
            "public",
            "protected",
            "private",
            "static",
            "final",
            "abstract",
            "synchronized",
            "native",
            "default",
        ],
    );
    if is_prefixed_word(body, &["class", "interface", "enum", "record"]) {
        types.push(clean_header(line));
    } else if line.starts_with("public ") && line.contains('(') && !line.ends_with(';') {
        functions.push(clean_header(line));
    }
}

fn scan_ts_line(
    line: &str,
    types: &mut Vec<String>,
    functions: &mut Vec<String>,
    imports: &mut Vec<String>,
) {
    if line.starts_with("import ") {
        imports.push(line.trim_end_matches(';').to_string());
        return;
    }
    let body = strip_modifiers(line, &["export", "default", "declare", "async", "abstract"]);
    if is_prefixed_word(body, &["class", "interface", "type", "enum"]) {
        types.push(clean_header(line));
    } else if body.starts_with("function ")
        || (line.starts_with("export const ") && line.contains("=>"))
    {
        functions.push(clean_header(line));
    }
}

fn scan_cpp_line(
    line: &str,
    types: &mut Vec<String>,
    functions: &mut Vec<String>,
    imports: &mut Vec<String>,
) {
    if line.starts_with("#include ") {
        imports.push(line.to_string());
        return;
    }
    if line.starts_with('#') || line.starts_with("using ") || line.starts_with("return ") {
        return;
    }
    let body = strip_modifiers(
        line,
        &[
            "inline",
            "static",
            "virtual",
            "explicit",
            "constexpr",
            "consteval",
            "extern",
            "friend",
        ],
    );
    if is_prefixed_word(body, &["class", "struct", "enum"]) && !line.ends_with(';') {
        types.push(clean_header(line));
        return;
    }
    if is_cpp_control_flow(body) || !body.contains('(') || !body.contains(')') {
        return;
    }
    if line.ends_with('{') || (line.ends_with("const") && !line.ends_with(';')) {
        functions.push(clean_header(line));
    }
}

fn is_cpp_control_flow(line: &str) -> bool {
    ["if", "for", "while", "switch", "catch", "else", "namespace"]
        .iter()
        .any(|kw| line.starts_with(kw) && line[kw.len()..].starts_with([' ', '(']))
}

fn is_prefixed_word(line: &str, keywords: &[&str]) -> bool {
    keywords
        .iter()
        .any(|kw| line.starts_with(kw) && line[kw.len()..].starts_with(' '))
}

fn clean_header(line: &str) -> String {
    let head = line.split('{').next().unwrap_or(line).trim();
    let trimmed = head.trim_end_matches(['=', ';']).trim();
    if trimmed.chars().count() > 120 {
        let mut out: String = trimmed.chars().take(117).collect();
        out.push_str("...");
        out
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_kotlin_symbols() {
        let src = r#"
import android.content.Context
internal object AppSearchMatcher {
    fun getMatchScore(query: String): Int? {
        return 0
    }
    private fun hidden(): Unit {}
}
"#;
        let digest = PolyglotAnalyzer::extract_digest(
            Path::new("app/src/main/java/AppSearchMatcher.kt"),
            src,
            "kt",
        );
        assert_eq!(digest.imports.len(), 1);
        assert_eq!(digest.types, vec!["internal object AppSearchMatcher"]);
        assert_eq!(
            digest.functions,
            vec!["fun getMatchScore(query: String): Int?"]
        );
    }

    #[test]
    fn extracts_ts_and_java_symbols() {
        let ts = "import { z } from 'zod';\nexport interface Config { a: string }\nexport async function loadConfig(): Promise<Config> {";
        let td = PolyglotAnalyzer::extract_digest(Path::new("src/config.ts"), ts, "ts");
        assert_eq!(td.imports.len(), 1);
        assert_eq!(td.types, vec!["export interface Config"]);
        assert_eq!(
            td.functions,
            vec!["export async function loadConfig(): Promise<Config>"]
        );

        let java =
            "import java.util.List;\npublic class Runner {\npublic void run(String[] args) {";
        let jd = PolyglotAnalyzer::extract_digest(Path::new("src/Runner.java"), java, "java");
        assert_eq!(jd.imports.len(), 1);
        assert_eq!(jd.types, vec!["public class Runner"]);
        assert_eq!(jd.functions, vec!["public void run(String[] args)"]);
    }

    #[test]
    fn extracts_cpp_symbols() {
        let cpp = r#"
#include <string_view>
class Engine {
public:
    constexpr int run(std::string_view input) const {
        if (input.empty()) {
            return 0;
        }
        return 1;
    }
};
"#;
        let cd = PolyglotAnalyzer::extract_digest(Path::new("src/engine.hpp"), cpp, "hpp");
        assert_eq!(cd.imports, vec!["#include <string_view>"]);
        assert_eq!(cd.types, vec!["class Engine"]);
        assert_eq!(
            cd.functions,
            vec!["constexpr int run(std::string_view input) const"]
        );
    }
}
