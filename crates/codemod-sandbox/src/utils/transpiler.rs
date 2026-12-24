//! TypeScript to JavaScript by blanking: types become spaces, so every token
//! keeps its line and column and errors point into the source as written.
//!
//! The rules (where a `;` or a parenthesis has to stand in for the type that
//! was there) are those of SWC's `swc_ts_fast_strip`, over oxc's AST.

use oxc::allocator::Allocator;
use oxc::ast::ast::*;
use oxc::ast_visit::{walk, Visit};
use oxc::parser::Parser;
use oxc::span::{GetSpan, SourceType, Span};

#[allow(dead_code)]
pub fn transpile(source: String, _filename: String) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(&source);
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if let Some(error) = parsed.errors.first() {
        let at = error
            .labels
            .as_ref()
            .and_then(|labels| labels.first())
            .map(|label| format!(" (line {})", line_of(source, label.offset())))
            .unwrap_or_default();
        return Err(format!("{error}{at}").into());
    }

    let program = &parsed.program;
    let mut strip = Strip {
        source,
        comments: &program.comments,
        code_start: program.hashbang.as_ref().map_or(0, |h| h.span.end),
        blanks: Vec::new(),
        overwrites: Vec::new(),
        unsupported: None,
    };
    strip.visit_program(program);
    if let Some((span, what)) = strip.unsupported {
        let line = line_of(source, span.start as usize);
        return Err(format!(
            "{what} (line {line}): only TypeScript that erases to JavaScript is supported"
        )
        .into());
    }

    let mut code = source.as_bytes().to_vec();
    for span in strip.blanks {
        blank(&mut code, source, span);
    }
    for (at, byte) in strip.overwrites {
        code[at as usize] = byte;
    }
    Ok(code)
}

fn line_of(source: &str, offset: usize) -> usize {
    source.as_bytes()[..offset.min(source.len())]
        .iter()
        .filter(|byte| **byte == b'\n')
        .count()
        + 1
}

/// Replace each character that isn't white space by white space of the same
/// length in UTF-8.
fn blank(code: &mut [u8], source: &str, span: Span) {
    for (i, c) in span.source_text(source).char_indices() {
        if is_space(c) {
            continue;
        }
        let at = span.start as usize + i;
        let space: &[u8] = match c.len_utf8() {
            1 => b" ",
            2 => "\u{a0}".as_bytes(),
            3 => "\u{2002}".as_bytes(),
            _ => " \u{feff}".as_bytes(),
        };
        code[at..at + space.len()].copy_from_slice(space);
    }
}

fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// ECMAScript's white space and line terminators.
fn is_space(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}

struct Strip<'s> {
    source: &'s str,
    /// In source order.
    comments: &'s [Comment],
    /// Where the first token can start: after a `#!` line.
    code_start: u32,
    blanks: Vec<Span>,
    /// Bytes to put in place once everything is blanked.
    overwrites: Vec<(u32, u8)>,
    /// The first syntax that needs code generated.
    unsupported: Option<(Span, &'static str)>,
}

impl Strip<'_> {
    fn blank(&mut self, start: u32, end: u32) {
        self.blanks.push(Span::new(start, end));
    }

    fn overwrite(&mut self, at: u32, byte: u8) {
        self.overwrites.push((at, byte));
    }

    fn unsupported(&mut self, span: Span, what: &'static str) {
        self.unsupported.get_or_insert((span, what));
    }

    /// Where the first token at or after `at` starts.
    fn next(&self, mut at: u32) -> u32 {
        let mut comment = self.comments.partition_point(|c| c.span.start < at);
        loop {
            let rest = &self.source[at as usize..];
            at += (rest.len() - rest.trim_start_matches(is_space).len()) as u32;
            match self.comments.get(comment) {
                Some(c) if c.span.start == at => at = c.span.end,
                _ => return at,
            }
            comment += 1;
        }
    }

    /// Where the last token before `at` ends.
    fn previous_end(&self, mut at: u32) -> u32 {
        let mut comment = self.comments.partition_point(|c| c.span.end <= at);
        loop {
            at = self.source[..at as usize].trim_end_matches(is_space).len() as u32;
            match comment.checked_sub(1).map(|i| &self.comments[i]) {
                Some(c) if c.span.end == at => at = c.span.start,
                _ => return at,
            }
            comment -= 1;
        }
    }

    fn byte(&self, at: u32) -> Option<u8> {
        self.source.as_bytes().get(at as usize).copied()
    }

    fn has_line_end(&self, start: u32, end: u32) -> bool {
        self.source[start as usize..end as usize].contains(is_line_end)
    }

    /// The keyword or name at `at`.
    fn word(&self, at: u32) -> &str {
        let rest = &self.source[at as usize..];
        let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '$');
        &rest[..end.unwrap_or(rest.len())]
    }

    /// Blank those of `keywords` among the words from `start` to `end`.
    fn blank_keywords(&mut self, start: u32, end: u32, keywords: &[&str]) {
        let mut at = self.next(start);
        while at < end {
            let word = self.word(at);
            let (len, listed) = (word.len() as u32, keywords.contains(&word));
            if len == 0 {
                return;
            }
            if listed {
                self.blank(at, at + len);
            }
            at = self.next(at + len);
        }
    }

    /// Blank the `?` or `!` of a binding, the last token before its type. The
    /// pattern's span covers both.
    fn blank_binding_mark(&mut self, binding: &BindingPattern) {
        let mark = match &binding.type_annotation {
            Some(annotation) => self.previous_end(annotation.span.start),
            None => binding.kind.span().end,
        };
        if matches!(self.byte(mark - 1), Some(b'?' | b'!')) {
            self.blank(mark - 1, mark);
        }
    }

    /// Blank the `?` or `!` after `at`.
    fn blank_mark(&mut self, at: u32) {
        let mark = self.next(at);
        if matches!(self.byte(mark), Some(b'?' | b'!')) {
            self.blank(mark, mark + 1);
        }
    }

    /// Blank an item of a list, with the comma after it.
    fn blank_item(&mut self, span: Span) {
        let comma = self.next(span.end);
        let end = if self.byte(comma) == Some(b',') {
            comma + 1
        } else {
            span.end
        };
        self.blank(span.start, end);
    }

    /// Blank a statement. The lines around it may now read as one statement:
    /// a `;` keeps them apart.
    fn blank_statement(&mut self, span: Span) {
        self.blank(span.start, span.end);
        let next = self.next(span.end);
        let previous = self.previous_end(span.start);
        if previous <= self.code_start
            || self.byte(previous - 1) == Some(b';')
            || !self.has_line_end(span.end, next)
        {
            return;
        }
        if matches!(
            self.byte(next),
            Some(b'(' | b'[' | b'`' | b'+' | b'-' | b'/')
        ) {
            self.overwrite(span.start, b';');
        }
    }

    /// Blank a class member, like [`Self::blank_statement`].
    fn blank_member(&mut self, span: Span) {
        self.blank(span.start, span.end);
        let next = self.next(span.end);
        if matches!(self.byte(next), Some(b'[' | b'*'))
            || matches!(self.word(next), "in" | "instanceof")
        {
            self.overwrite(span.start, b';');
        }
    }

    /// Blank the type of `expression as T` or `expression satisfies T`.
    fn blank_as(&mut self, expression: Span, end: u32) {
        self.blank(expression.end, end);
        let next = self.next(end);
        if matches!(self.byte(next), Some(b'(' | b'[' | b'`')) && self.has_line_end(end, next) {
            let keyword = self.next(expression.end);
            self.overwrite(keyword, b';');
        }
    }

    /// No line may end between `async`, `return`, `yield` or `throw` and an
    /// arrow function's `(`. When its type parameters contain one, the `(`
    /// moves to where they start.
    fn move_paren(&mut self, arrow: &ArrowFunctionExpression) {
        if let Some(parameters) = &arrow.type_parameters {
            let paren = self.next(parameters.span.end);
            if self.has_line_end(parameters.span.start, paren) {
                self.overwrite(paren, b' ');
                self.overwrite(parameters.span.start, b'(');
            }
        }
    }

    fn move_paren_of(&mut self, argument: Option<&Expression>) {
        if let Some(Expression::ArrowFunctionExpression(arrow)) = argument {
            if !arrow.r#async {
                self.move_paren(arrow);
            }
        }
    }

    /// The modifiers, `?` and `!` of a class member.
    fn member_marks(&mut self, member: Member) {
        let decorators_end = member.decorators.last().map_or(0, |d| d.span.end);
        let start = self.next(member.span.start.max(decorators_end));
        let key = member.key.span();
        let modifiers = ["public", "private", "protected", "readonly", "override"];
        let blanked = self.blanks.len();
        self.blank_keywords(start, key.start, &modifiers);
        let has_modifier = self.blanks.len() > blanked;

        let key_end = if member.computed {
            self.next(key.end) + 1
        } else {
            key.end
        };
        if member.has_mark {
            self.blank_mark(key_end);
        }

        let name = match member.key {
            PropertyKey::StaticIdentifier(name) => name.name.as_str(),
            _ => "",
        };
        // `private [key]` would read on from the member before it.
        if has_modifier
            && !member.is_static
            && member.decorators.is_empty()
            && (member.computed || member.generator || matches!(name, "in" | "instanceof"))
        {
            self.overwrite(start, b';');
        }
        // `get: T` would make the next member a getter.
        if member.is_bare && matches!(name, "get" | "set" | "static") {
            let after = self.next(key_end);
            if matches!(self.byte(after), Some(b':' | b'?' | b'!')) {
                self.overwrite(after, b';');
            }
        }
    }

    /// A type declaration as the body of `if`, `for` or `while`: an empty
    /// statement.
    fn body(&mut self, body: &Statement) {
        if body.as_declaration().is_some_and(is_type_only) {
            self.overwrite(body.span().start, b';');
        }
    }
}

struct Member<'m, 'a> {
    span: Span,
    decorators: &'m [Decorator<'a>],
    key: &'m PropertyKey<'a>,
    computed: bool,
    is_static: bool,
    generator: bool,
    /// Has a `?` or `!` after the key.
    has_mark: bool,
    /// A field without a value.
    is_bare: bool,
}

/// Declarations with nothing left at run time.
fn is_type_only(declaration: &Declaration) -> bool {
    match declaration {
        Declaration::TSInterfaceDeclaration(_)
        | Declaration::TSTypeAliasDeclaration(_)
        | Declaration::TSGlobalDeclaration(_) => true,
        Declaration::VariableDeclaration(d) => d.declare,
        Declaration::FunctionDeclaration(d) => d.declare || d.body.is_none(),
        Declaration::ClassDeclaration(d) => d.declare,
        Declaration::TSEnumDeclaration(d) => d.declare,
        Declaration::TSModuleDeclaration(d) => {
            d.declare
                || matches!(d.id, TSModuleDeclarationName::StringLiteral(_))
                || is_type_only_module(d)
        }
        Declaration::TSImportEqualsDeclaration(d) => d.import_kind.is_type(),
    }
}

/// A namespace of types only.
fn is_type_only_module(module: &TSModuleDeclaration) -> bool {
    match &module.body {
        None => false,
        Some(TSModuleDeclarationBody::TSModuleDeclaration(inner)) => is_type_only_module(inner),
        Some(TSModuleDeclarationBody::TSModuleBlock(block)) => block.body.iter().all(|statement| {
            let declaration = match statement {
                Statement::ExportNamedDeclaration(export) => export.declaration.as_ref(),
                _ => statement.as_declaration(),
            };
            match declaration {
                Some(
                    Declaration::TSInterfaceDeclaration(_) | Declaration::TSTypeAliasDeclaration(_),
                ) => true,
                Some(Declaration::TSModuleDeclaration(inner)) => is_type_only_module(inner),
                _ => false,
            }
        }),
    }
}

impl<'a> Visit<'a> for Strip<'_> {
    // Types.

    fn visit_ts_type_annotation(&mut self, it: &TSTypeAnnotation<'a>) {
        self.blank(it.span.start, it.span.end);
    }

    fn visit_ts_type_parameter_declaration(&mut self, it: &TSTypeParameterDeclaration<'a>) {
        self.blank(it.span.start, it.span.end);
    }

    fn visit_ts_type_parameter_instantiation(&mut self, it: &TSTypeParameterInstantiation<'a>) {
        self.blank(it.span.start, it.span.end);
    }

    fn visit_ts_this_parameter(&mut self, it: &TSThisParameter<'a>) {
        self.blank_item(it.span);
    }

    // Expressions.

    fn visit_ts_as_expression(&mut self, it: &TSAsExpression<'a>) {
        self.blank_as(it.expression.span(), it.span.end);
        self.visit_expression(&it.expression);
    }

    fn visit_ts_satisfies_expression(&mut self, it: &TSSatisfiesExpression<'a>) {
        self.blank_as(it.expression.span(), it.span.end);
        self.visit_expression(&it.expression);
    }

    fn visit_ts_instantiation_expression(&mut self, it: &TSInstantiationExpression<'a>) {
        self.blank(it.expression.span().end, it.span.end);
        self.visit_expression(&it.expression);
    }

    fn visit_ts_non_null_expression(&mut self, it: &TSNonNullExpression<'a>) {
        self.blank(it.span.end - 1, it.span.end);
        self.visit_expression(&it.expression);
    }

    fn visit_ts_type_assertion(&mut self, it: &TSTypeAssertion<'a>) {
        self.unsupported(it.span, "`<T>value`, write `value as T`");
    }

    fn visit_arrow_function_expression(&mut self, it: &ArrowFunctionExpression<'a>) {
        if it.r#async {
            self.move_paren(it);
        }
        walk::walk_arrow_function_expression(self, it);
        // No line may end between `)` and `=>`. When the return type
        // contains one, the `)` moves to where it ends.
        if let Some(returns) = &it.return_type {
            let paren = self.previous_end(returns.span.start) - 1;
            let arrow = self.next(returns.span.end);
            if self.has_line_end(paren, arrow) {
                self.blank(paren, paren + 1);
                let last = returns.span.source_text(self.source).chars().next_back();
                let len = last.map_or(1, char::len_utf8) as u32;
                let at = returns.span.end - len;
                self.overwrite(at, b')');
                for rest in at + 1..returns.span.end {
                    self.overwrite(rest, b' ');
                }
            }
        }
    }

    fn visit_return_statement(&mut self, it: &ReturnStatement<'a>) {
        walk::walk_return_statement(self, it);
        self.move_paren_of(it.argument.as_ref());
    }

    fn visit_yield_expression(&mut self, it: &YieldExpression<'a>) {
        walk::walk_yield_expression(self, it);
        self.move_paren_of(it.argument.as_ref());
    }

    fn visit_throw_statement(&mut self, it: &ThrowStatement<'a>) {
        walk::walk_throw_statement(self, it);
        self.move_paren_of(Some(&it.argument));
    }

    // Bindings.

    fn visit_binding_pattern(&mut self, it: &BindingPattern<'a>) {
        if it.optional {
            self.blank_binding_mark(it);
        }
        walk::walk_binding_pattern(self, it);
    }

    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        if it.definite {
            self.blank_binding_mark(&it.id);
        }
        walk::walk_variable_declarator(self, it);
    }

    fn visit_formal_parameter(&mut self, it: &FormalParameter<'a>) {
        if it.accessibility.is_some() || it.readonly || it.r#override {
            self.unsupported(it.span, "a parameter property");
        }
        walk::walk_formal_parameter(self, it);
    }

    // Classes.

    fn visit_class(&mut self, it: &Class<'a>) {
        if it.r#abstract {
            let decorators_end = it.decorators.last().map_or(0, |d| d.span.end);
            let start = it.span.start.max(decorators_end);
            self.blank_keywords(start, it.body.span.start, &["abstract"]);
        }
        if let (Some(first), Some(last)) = (it.implements.first(), it.implements.last()) {
            let keyword = self.previous_end(first.span.start) - "implements".len() as u32;
            self.blank(keyword, last.span.end);
        }
        walk::walk_class(self, it);
    }

    fn visit_method_definition(&mut self, it: &MethodDefinition<'a>) {
        if it.value.body.is_none() || it.r#type == MethodDefinitionType::TSAbstractMethodDefinition
        {
            self.blank_member(it.span);
            return;
        }
        self.member_marks(Member {
            span: it.span,
            decorators: &it.decorators,
            key: &it.key,
            computed: it.computed,
            is_static: it.r#static,
            generator: it.value.generator,
            has_mark: it.optional,
            is_bare: false,
        });
        walk::walk_method_definition(self, it);
    }

    fn visit_property_definition(&mut self, it: &PropertyDefinition<'a>) {
        if it.declare || it.r#type == PropertyDefinitionType::TSAbstractPropertyDefinition {
            self.blank_member(it.span);
            return;
        }
        self.member_marks(Member {
            span: it.span,
            decorators: &it.decorators,
            key: &it.key,
            computed: it.computed,
            is_static: it.r#static,
            generator: false,
            has_mark: it.optional || it.definite,
            is_bare: it.value.is_none(),
        });
        walk::walk_property_definition(self, it);
    }

    fn visit_accessor_property(&mut self, it: &AccessorProperty<'a>) {
        if it.r#type == AccessorPropertyType::TSAbstractAccessorProperty {
            self.blank_member(it.span);
            return;
        }
        self.member_marks(Member {
            span: it.span,
            decorators: &it.decorators,
            key: &it.key,
            computed: it.computed,
            is_static: it.r#static,
            generator: false,
            has_mark: it.definite,
            is_bare: false,
        });
        walk::walk_accessor_property(self, it);
    }

    fn visit_ts_index_signature(&mut self, it: &TSIndexSignature<'a>) {
        self.blank_member(it.span);
    }

    // Statements.

    fn visit_statement(&mut self, it: &Statement<'a>) {
        if it.as_declaration().is_some_and(is_type_only) {
            self.blank_statement(it.span());
        } else {
            walk::walk_statement(self, it);
        }
    }

    fn visit_import_declaration(&mut self, it: &ImportDeclaration<'a>) {
        if it.import_kind.is_type() {
            self.blank_statement(it.span);
            return;
        }
        for specifier in it.specifiers.iter().flatten() {
            if let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier {
                if specifier.import_kind.is_type() {
                    self.blank_item(specifier.span);
                }
            }
        }
    }

    fn visit_export_named_declaration(&mut self, it: &ExportNamedDeclaration<'a>) {
        if it.export_kind.is_type() || it.declaration.as_ref().is_some_and(is_type_only) {
            self.blank_statement(it.span);
            return;
        }
        for specifier in &it.specifiers {
            if specifier.export_kind.is_type() {
                self.blank_item(specifier.span);
            }
        }
        if let Some(declaration) = &it.declaration {
            self.visit_declaration(declaration);
        }
    }

    fn visit_export_all_declaration(&mut self, it: &ExportAllDeclaration<'a>) {
        if it.export_kind.is_type() {
            self.blank_statement(it.span);
        }
    }

    fn visit_export_default_declaration(&mut self, it: &ExportDefaultDeclaration<'a>) {
        let is_type = match &it.declaration {
            ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => true,
            ExportDefaultDeclarationKind::FunctionDeclaration(function) => function.body.is_none(),
            _ => false,
        };
        if is_type {
            self.blank_statement(it.span);
        } else {
            walk::walk_export_default_declaration(self, it);
        }
    }

    fn visit_ts_namespace_export_declaration(&mut self, it: &TSNamespaceExportDeclaration<'a>) {
        self.blank_statement(it.span);
    }

    fn visit_ts_enum_declaration(&mut self, it: &TSEnumDeclaration<'a>) {
        self.unsupported(it.span, "an enum");
    }

    fn visit_ts_module_declaration(&mut self, it: &TSModuleDeclaration<'a>) {
        self.unsupported(it.span, "a namespace with values");
    }

    fn visit_ts_import_equals_declaration(&mut self, it: &TSImportEqualsDeclaration<'a>) {
        self.unsupported(it.span, "`import x = ...`");
    }

    fn visit_ts_export_assignment(&mut self, it: &TSExportAssignment<'a>) {
        self.unsupported(it.span, "`export = ...`");
    }

    fn visit_if_statement(&mut self, it: &IfStatement<'a>) {
        walk::walk_if_statement(self, it);
        self.body(&it.consequent);
        if let Some(alternate) = &it.alternate {
            self.body(alternate);
        }
    }

    fn visit_for_statement(&mut self, it: &ForStatement<'a>) {
        walk::walk_for_statement(self, it);
        self.body(&it.body);
    }

    fn visit_for_in_statement(&mut self, it: &ForInStatement<'a>) {
        walk::walk_for_in_statement(self, it);
        self.body(&it.body);
    }

    fn visit_for_of_statement(&mut self, it: &ForOfStatement<'a>) {
        walk::walk_for_of_statement(self, it);
        self.body(&it.body);
    }

    fn visit_while_statement(&mut self, it: &WhileStatement<'a>) {
        walk::walk_while_statement(self, it);
        self.body(&it.body);
    }

    fn visit_do_while_statement(&mut self, it: &DoWhileStatement<'a>) {
        walk::walk_do_while_statement(self, it);
        self.body(&it.body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(source: &str) -> String {
        let code = transpile(source.to_string(), "a.ts".to_string()).unwrap();
        String::from_utf8(code).unwrap()
    }

    #[test]
    fn typescript_that_only_a_transform_can_remove_is_an_error() {
        for (source, what) in [
            (
                "class A { constructor(readonly a: number) {} }",
                "a parameter property",
            ),
            ("\nenum A { B }", "an enum (line 2)"),
            (
                "namespace A { export const b = 1 }",
                "a namespace with values",
            ),
            ("const a = <string>b;", "`<T>value`"),
            ("import a = require('a');", "`import x = ...`"),
            ("export = a;", "`export = ...`"),
        ] {
            let error = transpile(source.to_string(), "a.ts".to_string()).unwrap_err();
            assert!(error.to_string().starts_with(what), "{source}: {error}");
        }
    }

    #[test]
    fn a_syntax_error_names_its_line() {
        let error = transpile("let a;\nlet = = 1;".to_string(), "a.ts".to_string()).unwrap_err();
        assert!(error.to_string().ends_with("(line 2)"), "{error}");
    }

    /// Types become spaces: what is left stays where it was.
    #[test]
    fn types_are_blanked_in_place() {
        for (source, expected) in [
            ("let a: number = 1 as any;", "let a         = 1       ;"),
            ("let a!: T; b!.c;", "let a    ; b .c;"),
            ("f<T>(x satisfies T);", "f   (x            );"),
            ("(a, b?) => {};", "(a, b ) => {};"),
            (
                "function f<T>(this: T, a?: T): T {}",
                "function f   (         a    )    {}",
            ),
            (
                "import { type A, b } from 'x';",
                "import {         b } from 'x';",
            ),
            ("export { type A };", "export {        };"),
            (
                "export abstract class A<T> extends B<T> implements C, D {}",
                "export          class A    extends B                    {}",
            ),
            (
                "class A { declare a: T; private b?: T; static readonly c = 1 }",
                "class A {                       b    ; static          c = 1 }",
            ),
            // As many bytes as the character had.
            ("let a: 'é😀';", "let a   \u{a0} \u{feff} ;"),
        ] {
            let stripped = strip(source);
            assert_eq!(stripped, expected, "{source}");
            assert_eq!(stripped.len(), source.len());
        }
    }

    /// Where a type kept two lines apart, a `;` does.
    #[test]
    fn statements_stay_apart() {
        for (source, expected) in [
            ("a\ntype T = 1\n(b)", "a\n;         \n(b)"),
            ("a as T\n(b)", "a ;   \n(b)"),
            ("a as const\n[b]", "a ;       \n[b]"),
            ("if (a) type T = 1\nelse b", "if (a) ;         \nelse b"),
            (
                "class A { a = 1\n private [b] = 2 }",
                "class A { a = 1\n ;       [b] = 2 }",
            ),
            (
                "class A { a = 1\n declare b\n [c] = 2 }",
                "class A { a = 1\n ;        \n [c] = 2 }",
            ),
            ("class A { get: T\n b() {} }", "class A { get;  \n b() {} }"),
        ] {
            assert_eq!(strip(source), expected, "{source}");
        }
    }

    /// No line may end before an arrow function's `=>`, or between `return`
    /// or `async` and its `(`.
    #[test]
    fn arrow_functions_keep_their_parentheses_on_the_line() {
        for (source, expected) in [
            ("(a)\n : T => a", "(a \n   ) => a"),
            ("async <\nT>(a) => a", "async (\n   a) => a"),
            (
                "function f() { return <T,\n>(a) => a }",
                "function f() { return (  \n  a) => a }",
            ),
        ] {
            assert_eq!(strip(source), expected, "{source}");
        }
    }
}
