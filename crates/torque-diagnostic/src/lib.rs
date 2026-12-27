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

use ninjson::{Out, ToJson};
use torque_span::Span;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub start: u32,
    pub end: u32,
    pub severity: &'static str,
    pub file: u32,
}

impl ToJson for Diagnostic {
    fn to_json(&self, out: &mut Out<'_>) {
        out.object()
            .field("message", &self.message)
            .field("start", &self.start)
            .field("end", &self.end)
            .field("severity", self.severity);
    }
}

impl Diagnostic {
    pub fn error(span: Span, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            start: span.start,
            end: span.end,
            severity: "error",
            file: span.file,
        }
    }

    pub fn warning(span: Span, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            start: span.start,
            end: span.end,
            severity: "warning",
            file: span.file,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolInfo {
    pub name: String,
    pub kind: String,
    pub start: u32,
    pub end: u32,
    pub container_name: Option<String>,
    pub detail: Option<String>,
}

impl ToJson for SymbolInfo {
    fn to_json(&self, out: &mut Out<'_>) {
        let mut object = out.object();
        object
            .field("name", &self.name)
            .field("kind", &self.kind)
            .field("start", &self.start)
            .field("end", &self.end);
        if let Some(container_name) = &self.container_name {
            object.field("containerName", container_name);
        }
        if let Some(detail) = &self.detail {
            object.field("detail", detail);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncludeInfo {
    pub path: String,
    pub start: u32,
    pub end: u32,
}

impl ToJson for IncludeInfo {
    fn to_json(&self, out: &mut Out<'_>) {
        out.object()
            .field("path", &self.path)
            .field("start", &self.start)
            .field("end", &self.end);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub from_start: u32,
    pub from_end: u32,
    pub to_uri: String,
    pub to_start: u32,
    pub to_end: u32,
    pub from_file: u32,
}

impl ToJson for Definition {
    fn to_json(&self, out: &mut Out<'_>) {
        out.object()
            .field("fromStart", &self.from_start)
            .field("fromEnd", &self.from_end)
            .field("toUri", &self.to_uri)
            .field("toStart", &self.to_start)
            .field("toEnd", &self.to_end);
    }
}
