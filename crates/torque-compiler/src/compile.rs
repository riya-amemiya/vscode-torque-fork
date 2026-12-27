// Copyright 2026 Riya Amemiya.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use ninjson::{Out, ToJson, Value};

use torque_check::{FileAnalysis, check_files_select, check_incremental, env_uri_index};
use torque_parser::{ParseOutput, parse_file};

#[derive(Clone, Debug)]
pub struct SourceFileInput {
    pub uri: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct CompileResult {
    pub files: Vec<FileAnalysis>,
    pub parse_count: u32,
}

impl ToJson for CompileResult {
    fn to_json(&self, out: &mut Out<'_>) {
        out.object()
            .field("files", &self.files)
            .field("parseCount", &self.parse_count);
    }
}

struct CachedParse {
    text: String,
    file: u32,
    output: ParseOutput,
}

thread_local! {
    static PARSE_CACHE: RefCell<HashMap<String, CachedParse>> = RefCell::new(HashMap::new());
    static PARSE_COUNT: Cell<u32> = const { Cell::new(0) };
    static SOURCE_SET: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn is_in_source_set(uris: &[String], path: &str) -> bool {
    let suffix = format!("/{path}");
    uris.iter().any(|uri| uri == path || uri.ends_with(&suffix))
}

fn parse_cached(uri: String, text: String, file: u32) -> ParseOutput {
    PARSE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(hit) = cache.get(&uri)
            && hit.text == text
            && hit.file == file
        {
            return hit.output.clone();
        }
        PARSE_COUNT.with(|count| count.set(count.get() + 1));
        let output = parse_file(uri.clone(), text.clone(), file);
        cache.insert(
            uri,
            CachedParse {
                text,
                file,
                output: output.clone(),
            },
        );
        output
    })
}

pub fn compile(files: &[SourceFileInput]) -> CompileResult {
    compile_with_check(files, None)
}

pub fn compile_with_check(
    files: &[SourceFileInput],
    check_uris: Option<&[String]>,
) -> CompileResult {
    PARSE_COUNT.with(|count| count.set(0));
    let uris: Vec<String> = files.iter().map(|file| file.uri.clone()).collect();
    let mut parsed = Vec::new();
    let mut parse_diagnostics = Vec::new();
    for (index, file) in files.iter().enumerate() {
        let output = parse_cached(file.uri.clone(), file.text.clone(), index as u32);
        parse_diagnostics
            .extend(output.diagnostics_with_imports(|path| is_in_source_set(&uris, path)));
        parsed.push(output.file);
    }
    SOURCE_SET.with(|set| *set.borrow_mut() = uris);
    CompileResult {
        files: check_files_select(&parsed, parse_diagnostics, check_uris),
        parse_count: PARSE_COUNT.with(|count| count.get()),
    }
}

pub fn compile_incremental(uri: &str, text: &str) -> Option<CompileResult> {
    let index = env_uri_index(uri)?;
    PARSE_COUNT.with(|count| count.set(0));
    let output = parse_cached(uri.to_string(), text.to_string(), index);
    let diagnostics = SOURCE_SET
        .with(|set| output.diagnostics_with_imports(|path| is_in_source_set(&set.borrow(), path)));
    let analysis = check_incremental(output.file, diagnostics)?;
    Some(CompileResult {
        files: vec![analysis],
        parse_count: PARSE_COUNT.with(|count| count.get()),
    })
}

struct Input {
    files: Vec<SourceFileInput>,
    check_uris: Option<Vec<String>>,
    incremental: bool,
}

fn read_string(value: Option<Value>, name: &str) -> Result<String, String> {
    match value {
        Some(Value::String(text)) => Ok(text),
        _ => Err(format!("expected a string for `{name}`")),
    }
}

fn read_source_file(value: Value) -> Result<SourceFileInput, String> {
    let Value::Object(mut fields) = value else {
        return Err("expected an object in `files`".into());
    };
    Ok(SourceFileInput {
        uri: read_string(fields.remove("uri"), "uri")?,
        text: read_string(fields.remove("text"), "text")?,
    })
}

fn read_input(input: &str) -> Result<Input, String> {
    let Value::Object(mut fields) = ninjson::parse(input).map_err(|error| error.to_string())?
    else {
        return Err("expected an object".into());
    };
    let Some(Value::Array(files)) = fields.remove("files") else {
        return Err("expected an array for `files`".into());
    };
    Ok(Input {
        files: files
            .into_iter()
            .map(read_source_file)
            .collect::<Result<_, _>>()?,
        check_uris: match fields.remove("checkUris") {
            None | Some(Value::Null) => None,
            Some(Value::Array(uris)) => Some(
                uris.into_iter()
                    .map(|uri| read_string(Some(uri), "checkUris"))
                    .collect::<Result<_, _>>()?,
            ),
            Some(_) => return Err("expected an array for `checkUris`".into()),
        },
        incremental: match fields.remove("incremental") {
            None => false,
            Some(Value::Bool(incremental)) => incremental,
            Some(_) => return Err("expected a boolean for `incremental`".into()),
        },
    })
}

pub fn compile_json(input: &str) -> String {
    match read_input(input) {
        Ok(parsed) if parsed.incremental && parsed.files.len() == 1 => {
            let file = &parsed.files[0];
            ninjson::to_string(&compile_incremental(&file.uri, &file.text).unwrap_or(
                CompileResult {
                    files: Vec::new(),
                    parse_count: 0,
                },
            ))
        }
        Ok(parsed) => ninjson::to_string(&compile_with_check(
            &parsed.files,
            parsed.check_uris.as_deref(),
        )),
        Err(error) => ninjson::to_string(&Value::from([
            (
                "files",
                Value::Array(vec![Value::from([
                    ("uri", Value::from("")),
                    (
                        "diagnostics",
                        Value::Array(vec![Value::from([
                            (
                                "message",
                                Value::from(format!("Invalid compiler input: {error}")),
                            ),
                            ("start", Value::from(0)),
                            ("end", Value::from(0)),
                            ("severity", Value::from("error")),
                            ("file", Value::from(0)),
                        ])]),
                    ),
                    ("symbols", Value::Array(Vec::new())),
                    ("includes", Value::Array(Vec::new())),
                    ("definitions", Value::Array(Vec::new())),
                ])]),
            ),
            ("parseCount", Value::from(0)),
        ])),
    }
}
