//! Value-flow facts for one module: the graph a language's fact builder
//! fills in and the queries in [`crate::query`] walk.

use language_core::{ByteRange, FlowEdgeKind, FlowNodeKind, MutationConfidence, MutationKind};
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::HashMap;
use std::sync::Arc;

/// A name in the facts: one shared copy per distinct name in a file.
pub type Name = Arc<str>;

/// One struct field, pinned to its declaration: the file it is written in
/// and the range of its name. Two accesses with equal keys read and write
/// the same slot. A field the builder could not pin (unresolved, or defined
/// outside the workspace) is not recorded, so it gets no edge.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldKey {
    pub file: Arc<std::path::Path>,
    pub range: ByteRange,
}

/// A read or store of a field [`FieldKey`].
///
/// A store is either the member written by `s.field = v` or the value of a
/// struct literal field (`S { field: v }`, including `S { field }`). A read
/// is any other `s.field`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldAccess {
    pub key: FieldKey,
    /// `s.field = v` or a struct-literal field, not a read.
    pub store: bool,
}

/// Element reads and stored values for one file-local container slot.
#[derive(Debug)]
pub struct ContainerSlot {
    pub reads: Vec<u32>,
    pub stores: Vec<u32>,
}

/// A node of the value-flow graph.
#[derive(Debug, Clone)]
pub struct FlowNode {
    pub range: ByteRange,
    pub kind: FlowNodeKind,
    pub name: Option<Name>,
    /// Parameter position.
    pub index: Option<u32>,
    /// Innermost enclosing function (index into [`FileFlow::functions`]).
    pub function: Option<u32>,
    /// True for a binding (as opposed to an expression).
    pub binding: bool,
}

/// A function, arrow function or method in the module.
#[derive(Debug, Clone)]
pub struct FunctionFact {
    pub range: ByteRange,
    /// The function's node in the value-flow graph.
    pub node: u32,
    pub name: Option<Name>,
    /// Where the name is written: the declaration's identifier, the variable
    /// or property it is assigned to, or the method key.
    pub name_range: Option<ByteRange>,
    /// Enclosing function.
    pub parent: Option<u32>,
    /// The class node, for methods.
    pub class_node: Option<u32>,
    /// `get p() {}` or `set p(v) {}`: run by reading or writing the
    /// property, not by calling it.
    pub accessor: Option<Accessor>,
}

/// Which side of a property an accessor function runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accessor {
    Get,
    Set,
}

/// What a variadic parameter collects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variadic {
    /// `...rest`, `*args`: the positional arguments past the others.
    Positional,
    /// `**kwargs`: the keyword arguments no other parameter takes.
    Keywords,
}

/// What a call calls, as far as one module can tell.
#[derive(Debug, Clone)]
pub enum CalleeFact {
    /// The callee expression's node.
    Node(u32),
    /// `object.property(…)`.
    Member { object: u32, property: Name },
}

/// A call, `new` or JSX element.
#[derive(Debug, Clone)]
pub struct CallFact {
    pub range: ByteRange,
    /// Function the call is made from. `None` for module top-level code.
    pub function: Option<u32>,
    pub callee: CalleeFact,
    pub callee_text: Name,
    pub args: Box<[u32]>,
    /// How each argument is passed, by position in `args`, when any is not
    /// plain positional: `Some(name)` for a keyword argument (Python
    /// `f(x=1)`), `Some("*")` / `Some("**")` for unpacking, `Some("...")` for
    /// a spread. Empty when every argument is positional.
    pub arg_names: Box<[Option<Name>]>,
    pub is_new: bool,
    pub is_jsx: bool,
}

/// A place that changes a binding or the value it holds.
#[derive(Debug, Clone)]
pub struct MutationFact {
    /// The binding's node.
    pub binding: u32,
    pub range: ByteRange,
    pub kind: MutationKind,
    pub confidence: MutationConfidence,
    pub name: Option<Name>,
    pub function: Option<u32>,
}

/// An import binding.
#[derive(Debug, Clone)]
pub struct ImportFact {
    pub module: String,
    /// The name asked of the module (`default` for a default import).
    pub name: String,
    pub namespace: bool,
}

/// A key-preserving mapping of a namespace or closed object's entries.
/// Only the requested key is resolved; the callback is not executed.
#[derive(Debug)]
pub struct BoundEntries {
    pub source: BoundEntriesSource,
    /// Call node for the `.bind` expression inside the mapper.
    pub bind: u32,
}

#[derive(Debug)]
pub enum BoundEntriesSource {
    Namespace(String),
    Object(u32),
}

/// A property or method declaration, distinct from the value it stores.
#[derive(Debug)]
pub struct MemberDecl {
    pub name: Name,
    pub range: ByteRange,
    pub kind: language_core::SymbolKind,
    pub is_static: bool,
}

/// [`FileFlow::member_declarations`] and [`FileFlow::member_accesses`] by
/// range, so a lookup by range does not scan them all.
#[derive(Debug, Default)]
pub struct MemberRanges {
    /// A declaration's range -> (its class or object node, the position of
    /// the first declaration there with the same name and staticness).
    pub declarations: FxHashMap<ByteRange, (u32, usize)>,
    /// A range or name range -> the first access with it.
    pub accesses: FxHashMap<ByteRange, usize>,
}

#[derive(Debug)]
pub struct MemberAccess {
    pub name: Name,
    pub name_range: ByteRange,
    pub range: ByteRange,
    pub receiver: u32,
}

/// A type name the declared-type lookups can follow (see
/// [`FileFlow::type_decls`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeName {
    /// A declaration in this file: index into [`FileFlow::type_decls`].
    Local(u32),
    /// An imported name: the import binding's node.
    Import(u32),
    /// `this`: the type the member was found on.
    This,
}

/// A declared type, one name per part of a union. A type with any part the
/// lookups cannot follow (`any`, a type parameter, a conditional type, a
/// global) is not recorded at all.
pub type DeclaredType = Box<[TypeName]>;

/// Contextual types offered by one overload for inline function arguments.
#[derive(Debug)]
pub struct CallbackSignature {
    pub min_args: usize,
    pub max_args: usize,
    /// Argument position -> declared parameter types of the function argument.
    pub callbacks: Vec<(usize, Vec<Option<DeclaredType>>)>,
}

/// A member declared on a type: a method or property signature, or a class
/// member. Overloads of one method are one member.
#[derive(Debug)]
pub struct TypeMember {
    pub name: Name,
    pub name_range: ByteRange,
    /// The whole signature or member (what a call-graph edge points at).
    pub range: ByteRange,
    pub kind: language_core::SymbolKind,
    pub is_static: bool,
    /// A method's return type, a property's type. None when not known, or
    /// when overloads disagree.
    pub ty: Option<DeclaredType>,
}

/// A type declaration: an interface, a type alias, a type literal, a
/// function type, a class (with or without bodies), or a `declare
/// function`'s signatures. Declarations only: nothing here runs.
#[derive(Debug)]
pub struct TypeDecl {
    pub name: Option<Name>,
    /// The declared name, which an import of it resolves to. None for a
    /// type literal or function type written in place.
    pub name_range: Option<ByteRange>,
    pub range: ByteRange,
    /// For a class: its node. Its instances are looked up as the class's.
    pub class_node: Option<u32>,
    /// `type A = B | C`: the type it names, followed instead of members.
    /// `Some(None)` when that type is not known.
    pub alias: Option<Option<DeclaredType>>,
    pub members: Vec<TypeMember>,
    /// Call signatures, by their range: what calling a value of this type
    /// returns (None: not known).
    pub calls: Vec<(ByteRange, Option<DeclaredType>)>,
    /// Construct signatures: what `new` on a value of this type makes.
    pub constructs: Vec<(ByteRange, Option<DeclaredType>)>,
    /// `interface A extends B, C`.
    pub extends: Vec<TypeName>,
}

impl TypeDecl {
    /// A declaration at range with nothing in it yet.
    pub fn new(range: ByteRange) -> Self {
        TypeDecl {
            name: None,
            name_range: None,
            range,
            class_node: None,
            alias: None,
            members: Vec::new(),
            calls: Vec::new(),
            constructs: Vec::new(),
            extends: Vec::new(),
        }
    }
}

/// `return param ? yes : no`, for a plain, unreassigned parameter.
#[derive(Debug)]
pub struct GuardedReturn {
    pub expression: u32,
    pub parameter: usize,
    pub yes: u32,
    pub no: u32,
}

/// Value-flow facts for one module.
#[derive(Debug, Default)]
pub struct FileFlow {
    pub nodes: Vec<FlowNode>,
    /// `out_edges[n]`: nodes the value of `n` flows to.
    pub out_edges: Adjacency,
    /// `in_edges[n]`: nodes whose value flows into `n`.
    pub in_edges: Adjacency,
    /// Node ids sorted by range, for [`FileFlow::exact`].
    pub by_span: Vec<u32>,
    pub functions: Vec<FunctionFact>,
    pub fn_by_node: FxHashMap<u32, u32>,
    pub calls: Vec<CallFact>,
    /// Python descriptor decorator applications, by call range.
    pub descriptor_decorators: FxHashSet<ByteRange>,
    /// Python attribute reads to check for getter calls (not ordinary calls).
    pub getter_reads: Vec<CallFact>,
    pub call_by_node: FxHashMap<u32, u32>,
    /// Direct array literal elements in the argument list of a potential JS `.apply`.
    pub apply_arguments: FxHashMap<ByteRange, Box<[u32]>>,
    /// Dynamic `this` expression -> function supplying it (skipping arrows).
    pub explicit_this: FxHashMap<u32, u32>,
    pub mutations: Vec<MutationFact>,
    pub imports: FxHashMap<u32, ImportFact>,
    /// Parameter bindings with an object pattern, by binding node.
    /// None means a projection we cannot follow (rest, computed, array).
    pub parameter_properties: FxHashMap<u32, Option<Box<[Name]>>>,
    /// `Object.fromEntries(Object.entries(ns).map(([k, v]) => [k, v.bind(...) ]))`.
    pub bound_entries: FxHashMap<u32, BoundEntries>,
    /// Export site of `export * as ns from './m'` -> module specifier.
    pub namespace_reexports: FxHashMap<ByteRange, String>,
    /// `for (... of Object.values(o))`: right-hand node -> `o`.
    pub iterated_object_values: FxHashMap<u32, u32>,
    /// Object literals containing a spread or unknown computed key.
    pub open_objects: FxHashSet<u32>,
    /// Ordered members of object spreads and fresh `Object.assign` results.
    pub object_copies: FxHashMap<u32, Vec<ObjectPart>>,
    /// Local copy sources that may have been modified after creation.
    pub unstable_shapes: FxHashSet<u32>,
    /// Reverse/forward local projection hops over known copied/awaited fields.
    pub aggregate_sources: FxHashMap<u32, u32>,
    pub aggregate_reads: FxHashMap<u32, Vec<u32>>,
    /// Simple local functions with a single, unconditional return expression.
    pub simple_returns: FxHashMap<u32, (u32, bool)>,
    /// Function node -> direct return guarded by a parameter's truthiness.
    pub guarded_returns: FxHashMap<u32, GuardedReturn>,
    /// Call argument expressions whose truthiness is known syntactically.
    pub argument_truthiness: FxHashMap<u32, bool>,
    /// Bindings with a syntactic reassignment (including compound writes).
    pub rebound_bindings: FxHashSet<u32>,
    /// Object literal node -> (property name, value node).
    pub object_members: FxHashMap<u32, Vec<(Name, u32)>>,
    /// A binding `obj` -> `(name, value)` for each `obj.name = value`
    /// (and `obj["name"] = value` when the key is a string). A later call
    /// `obj.name()` may call that value. Not a member of an object literal
    /// or a class: those live in [`Self::object_members`] and
    /// [`Self::class_methods`].
    pub binding_stores: FxHashMap<u32, Vec<(Name, u32)>>,
    /// Class node -> (method name, function).
    pub class_methods: FxHashMap<u32, Vec<(Name, u32)>>,
    /// Class node -> (field name, the field's node). The initializer flows
    /// into the field's node with a `store` edge.
    pub class_fields: FxHashMap<u32, Vec<(Name, u32)>>,
    /// Object literal or class node -> (property name, possible value) for
    /// own properties installed with a statically known descriptor.
    pub descriptor_values: FxHashMap<u32, Vec<(Name, u32)>>,
    /// Class or object literal node -> declared members (not their values).
    pub member_declarations: FxHashMap<u32, Vec<MemberDecl>>,
    pub member_accesses: Vec<MemberAccess>,
    /// See [`FileFlow::member_ranges`].
    pub member_ranges: std::sync::OnceLock<MemberRanges>,
    /// A `this` node -> its class and whether it means the constructor.
    pub class_receivers: FxHashMap<u32, (u32, bool)>,
    /// Binding, field or function -> annotated class's constructor binding.
    /// A call/return hint, not an edge in the public value-flow graph.
    pub instance_types: FxHashMap<u32, u32>,
    /// A generic factory's function node -> the parameter position whose
    /// class is instantiated by the return type (`cls: type[T] -> T`).
    pub instance_return_parameters: FxHashMap<u32, u32>,
    /// Declared types (see [`TypeDecl`]). Only call and member resolution
    /// reads them; they add no value-flow edges.
    pub type_decls: Vec<TypeDecl>,
    /// Class node -> its entry in `type_decls`.
    pub class_types: FxHashMap<u32, u32>,
    /// A binding -> its declared type (`q: QueryBuilder`, `declare const
    /// knex: Knex`, a `declare function`'s signatures).
    pub value_types: FxHashMap<u32, DeclaredType>,
    /// A function's node -> its declared return type.
    pub return_types: FxHashMap<u32, DeclaredType>,
    /// Function node -> signatures that can contextually type inline callbacks.
    pub callback_signatures: FxHashMap<u32, Vec<CallbackSignature>>,
    /// Untyped inline parameter binding -> (outer call index, argument position).
    pub callback_parameters: FxHashMap<u32, (u32, usize)>,
    /// `require("m")` call node -> "m".
    pub requires: FxHashMap<u32, String>,
    /// CommonJS exports: `module.exports = v` (None) and `exports.f = v`,
    /// `module.exports.f = v` (Some("f")), with the value's node.
    pub commonjs_exports: Vec<(Option<String>, u32)>,
    /// The key of a `property` edge into a destructured binding:
    /// `const { f: g } = o` gives (o, g) -> "f".
    pub property_keys: FxHashMap<(u32, u32), String>,
    /// Class node -> its `extends` expression's node.
    pub class_extends: FxHashMap<u32, u32>,
    /// `super` in `super(…)` and `super.m(…)`.
    pub super_nodes: FxHashSet<u32>,
    /// The position of an `element` edge into a destructured binding:
    /// `const [a, b] = v` gives (v, b) -> 1.
    pub element_index: FxHashMap<(u32, u32), u32>,
    /// Array literal node -> its elements' value nodes by position (up to
    /// the first spread; holes are None).
    pub array_elements: FxHashMap<u32, Vec<Option<u32>>>,
    /// `import("m")` node -> "m".
    pub dynamic_imports: FxHashMap<u32, String>,
    /// Type-position `import("m")` (`type X = import("m").Foo`): the type's
    /// range and the specifier. Not a value, so it is not in
    /// [`Self::dynamic_imports`].
    pub type_imports: Vec<(ByteRange, String)>,
    /// Edges that come from a builtin method model (`.then(cb)`,
    /// `.map(cb)`, …) rather than from syntax: they go through a call, so
    /// `throughCalls: false` does not follow them.
    pub model_edges: FxHashSet<(u32, u32)>,
    pub loops: Vec<ByteRange>,
    /// Module-level bindings by name, for languages whose imports name a
    /// module's top-level names directly (Python). Empty for JavaScript,
    /// whose exports the host resolves itself.
    pub module_bindings: FxHashMap<Name, u32>,
    /// A binding, field or function node -> the node of its declared type
    /// (`repo: OrderRepository`, `def f() -> Repo`). Only call resolution
    /// reads it: `repo.find()` looks for `find` on what the type may be.
    pub annotations: FxHashMap<u32, u32>,
    /// A binding, field or function node -> its declared type as written.
    pub declared_types: FxHashMap<u32, Name>,
    /// Function index -> the decorators written on it, as written.
    pub decorators: FxHashMap<u32, Vec<Name>>,
    /// Names written among values that are not values themselves, as
    /// (start, end): the `x` of a Python `f(x=1)`. Value queries answer
    /// nothing for them instead of answering for what is around them.
    pub not_values: FxHashSet<(u32, u32)>,
    /// Parameter bindings that collect the rest of the arguments: `...rest`,
    /// `*args` (positional) and `**kwargs` (keywords).
    pub variadic: FxHashMap<u32, Variadic>,
    /// A method's first parameter is the object it is called on (Python's
    /// `self`), so a method call's arguments start at its second parameter.
    pub bound_self: bool,
    /// Reads and stores of a struct field the builder could pin to one
    /// declaration. Empty unless the language records them (Rust). The
    /// one-hop `calls` / `returns` answers link a store to the reads of the
    /// same key. Indexed by flow node.
    pub field_accesses: FxHashMap<u32, Vec<FieldAccess>>,
    pub container_slots: Vec<ContainerSlot>,
    /// Node -> (slot index, is a stored value). Kept separate from the
    /// intraprocedural edges because a slot can be used in several functions.
    pub container_sites: FxHashMap<u32, Vec<(u32, bool)>>,
    /// Exact local registry read -> reaching value, or None when the
    /// registry may not supply one. Unlike container_sites this is keyed
    /// and ordered, and may be used to resolve an invocation.
    pub registry_reads: FxHashMap<u32, Option<u32>>,
    /// Call site -> registry member read, for `registry[key](...)`.
    pub registry_member_calls: FxHashMap<ByteRange, u32>,
    /// Syntax the builder saw but does not model, by what it is. Values that
    /// pass through it are not connected to where they go. Used to measure
    /// coverage; queries do not read it.
    pub skipped: HashMap<String, u32>,
    /// Approximate heap bytes held, set when the facts are built.
    pub bytes: usize,
}

#[derive(Debug)]
pub enum ObjectPart {
    Member(Name, u32),
    Spread(u32),
    /// A tuple spread into the argument list, not into an object literal.
    Arguments(u32),
    Unknown,
}

impl FileFlow {
    /// Members by range, built on the first lookup. Ties go to the first
    /// owner in `member_declarations`' order and the first access, as a
    /// scan in that order would find.
    pub fn member_ranges(&self) -> &MemberRanges {
        self.member_ranges.get_or_init(|| {
            let mut ranges = MemberRanges::default();
            for (owner, decls) in &self.member_declarations {
                let mut firsts = FxHashMap::default();
                for (position, decl) in decls.iter().enumerate() {
                    let first = *firsts.entry((&decl.name, decl.is_static)).or_insert(position);
                    ranges.declarations.entry(decl.range).or_insert((*owner, first));
                }
            }
            for (position, access) in self.member_accesses.iter().enumerate() {
                ranges.accesses.entry(access.name_range).or_insert(position);
                ranges.accesses.entry(access.range).or_insert(position);
            }
            ranges
        })
    }

    /// Whether `range` is a name that is not a value (see `not_values`).
    pub fn is_not_value(&self, range: ByteRange) -> bool {
        self.not_values.contains(&(range.start, range.end))
    }

    /// The node with exactly this range.
    pub fn exact(&self, range: ByteRange) -> Option<u32> {
        let key = (range.start, range.end);
        self.by_span
            .binary_search_by_key(&key, |id| {
                let range = self.nodes[*id as usize].range;
                (range.start, range.end)
            })
            .ok()
            .map(|position| self.by_span[position])
    }

    /// The nodes that start inside `range`.
    pub fn nodes_within(&self, range: ByteRange) -> impl Iterator<Item = u32> + '_ {
        let start = |id: &u32| self.nodes[*id as usize].range.start;
        let first = self.by_span.partition_point(|id| start(id) < range.start);
        self.by_span[first..]
            .iter()
            .copied()
            .take_while(move |id| start(id) < range.end)
    }

    /// The node for a syntax range: the exact one, else the tightest node
    /// around it, else the widest node inside it.
    pub fn locate(&self, range: ByteRange) -> Option<u32> {
        if self.is_not_value(range) {
            return None;
        }
        if let Some(found) = self.exact(range) {
            return Some(found);
        }
        let around = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| range.is_within(&n.range))
            .min_by_key(|(_, n)| n.range.len());
        if let Some((index, _)) = around {
            return Some(index as u32);
        }
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.range.is_within(&range))
            .max_by_key(|(_, n)| n.range.len())
            .map(|(index, _)| index as u32)
    }

    /// Heap bytes of the range index.
    pub fn span_index_bytes(&self) -> usize {
        self.by_span.capacity() * 4
    }

    /// Approximate heap bytes: the arrays, the maps by capacity, the names.
    pub fn estimate_bytes(&self, names: &FxHashSet<Name>) -> usize {
        use std::mem::size_of;
        let map = |capacity: usize, entry: usize| capacity * (entry + 1);
        let lists = |lists: &FxHashMap<u32, Vec<(Name, u32)>>| {
            map(lists.capacity(), 32)
                + lists
                    .values()
                    .map(|list| list.capacity() * size_of::<(Name, u32)>())
                    .sum::<usize>()
        };
        self.nodes.capacity() * size_of::<FlowNode>()
            + self.out_edges.bytes()
            + self.in_edges.bytes()
            + self.by_span.capacity() * 4
            + self.functions.capacity() * size_of::<FunctionFact>()
            + (self.calls.capacity() + self.getter_reads.capacity()) * size_of::<CallFact>()
            + map(
                self.descriptor_decorators.capacity(),
                size_of::<ByteRange>(),
            )
            + self.calls.iter().map(|c| c.args.len() * 4).sum::<usize>()
            + self.mutations.capacity() * size_of::<MutationFact>()
            + map(self.fn_by_node.capacity(), 8)
            + map(self.call_by_node.capacity(), 8)
            + map(self.apply_arguments.capacity(), 8 + size_of::<Box<[u32]>>())
            + self
                .apply_arguments
                .values()
                .map(|args| args.len() * 4)
                .sum::<usize>()
            + map(self.explicit_this.capacity(), 8)
            + map(self.imports.capacity(), 4 + size_of::<ImportFact>())
            + self.type_imports.capacity() * size_of::<(ByteRange, String)>()
            + self
                .type_imports
                .iter()
                .map(|(_, module)| module.capacity())
                .sum::<usize>()
            + lists(&self.object_members)
            + map(
                self.object_copies.capacity(),
                size_of::<(u32, Vec<ObjectPart>)>(),
            )
            + self
                .object_copies
                .values()
                .map(|parts| parts.capacity() * size_of::<ObjectPart>())
                .sum::<usize>()
            + map(self.aggregate_sources.capacity(), 8)
            + map(self.unstable_shapes.capacity(), 4)
            + map(self.aggregate_reads.capacity(), 32)
            + self
                .aggregate_reads
                .values()
                .map(|reads| reads.capacity() * 4)
                .sum::<usize>()
            + map(self.simple_returns.capacity(), 12)
            + map(self.rebound_bindings.capacity(), 4)
            + lists(&self.binding_stores)
            + map(self.namespace_reexports.capacity(), 32)
            + map(self.iterated_object_values.capacity(), 8)
            + lists(&self.class_methods)
            + lists(&self.class_fields)
            + lists(&self.descriptor_values)
            + self.member_accesses.capacity() * size_of::<MemberAccess>()
            + map(self.member_declarations.capacity(), 32)
            + self
                .member_declarations
                .values()
                .map(|decls| decls.capacity() * size_of::<MemberDecl>())
                .sum::<usize>()
            + map(self.instance_types.capacity(), 8)
            + map(self.instance_return_parameters.capacity(), 8)
            + map(self.class_receivers.capacity(), 12)
            + self.type_decls.capacity() * size_of::<TypeDecl>()
            + self
                .type_decls
                .iter()
                .map(|decl| {
                    decl.members.capacity() * size_of::<TypeMember>()
                        + (decl.calls.capacity() + decl.constructs.capacity())
                            * size_of::<(ByteRange, Option<DeclaredType>)>()
                        + decl.extends.capacity() * size_of::<TypeName>()
                })
                .sum::<usize>()
            + map(self.class_types.capacity(), 8)
            + map(self.value_types.capacity(), 20)
            + map(self.return_types.capacity(), 20)
            + map(self.model_edges.capacity(), 8)
            + map(self.not_values.capacity(), 8)
            + map(self.field_accesses.capacity(), 32)
            + self
                .field_accesses
                .values()
                .map(|list| {
                    list.capacity() * size_of::<FieldAccess>()
                        + list
                            .iter()
                            .map(|access| access.key.file.as_os_str().len())
                            .sum::<usize>()
                })
                .sum::<usize>()
            + self.container_slots.capacity() * size_of::<ContainerSlot>()
            + self
                .container_slots
                .iter()
                .map(|slot| (slot.reads.capacity() + slot.stores.capacity()) * size_of::<u32>())
                .sum::<usize>()
            + map(self.container_sites.capacity(), 32)
            + self
                .container_sites
                .values()
                .map(|sites| sites.capacity() * size_of::<(u32, bool)>())
                .sum::<usize>()
            + map(
                self.registry_reads.capacity(),
                size_of::<(u32, Option<u32>)>(),
            )
            + map(
                self.registry_member_calls.capacity(),
                size_of::<(ByteRange, u32)>(),
            )
            + names.iter().map(|name| name.len() + 16).sum::<usize>()
    }

    /// From a stored value to element reads, or from a read to stored values.
    pub(crate) fn container_hops(
        &self,
        node: u32,
        backward: bool,
    ) -> impl Iterator<Item = u32> + '_ {
        self.container_sites
            .get(&node)
            .into_iter()
            .flatten()
            .filter(move |(_, store)| *store != backward)
            .flat_map(move |(slot, _)| {
                let slot = &self.container_slots[*slot as usize];
                if backward {
                    &slot.stores
                } else {
                    &slot.reads
                }
            })
            .copied()
    }

    /// Sort the node ids by range, for [`FileFlow::exact`]. Call once all
    /// nodes are added.
    pub fn index_spans(&mut self) {
        let mut by_span: Vec<u32> = (0..self.nodes.len() as u32).collect();
        by_span.sort_unstable_by_key(|id| {
            let range = self.nodes[*id as usize].range;
            (range.start, range.end)
        });
        self.by_span = by_span;
    }

    /// The innermost function around a range.
    pub fn function_at(&self, range: ByteRange) -> Option<u32> {
        self.functions
            .iter()
            .enumerate()
            .filter(|(_, f)| range.is_within(&f.range))
            .min_by_key(|(_, f)| f.range.len())
            .map(|(index, _)| index as u32)
    }

    /// The class a function is a method of, looking through nested functions
    /// (an arrow function inside a method still sees the method's `this`).
    pub fn class_of(&self, function: Option<u32>) -> Option<u32> {
        let mut current = function;
        while let Some(index) = current {
            let fact = &self.functions[index as usize];
            if fact.class_node.is_some() {
                return fact.class_node;
            }
            current = fact.parent;
        }
        None
    }
}

/// Edges by node, in one array: node `n`'s are
/// `edges[offsets[n]..offsets[n + 1]]`, in the order they were added.
#[derive(Debug, Default, Clone)]
pub struct Adjacency {
    offsets: Vec<u32>,
    edges: Vec<(u32, FlowEdgeKind)>,
}

impl Adjacency {
    pub fn from_lists(lists: Vec<Vec<(u32, FlowEdgeKind)>>) -> Self {
        let total = lists.iter().map(Vec::len).sum();
        let mut offsets = Vec::with_capacity(lists.len() + 1);
        let mut edges = Vec::with_capacity(total);
        offsets.push(0);
        for list in lists {
            edges.extend(list);
            offsets.push(edges.len() as u32);
        }
        Adjacency { offsets, edges }
    }

    /// Number of edges.
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Heap bytes held.
    pub fn bytes(&self) -> usize {
        self.offsets.capacity() * 4 + self.edges.capacity() * 8
    }
}

impl std::ops::Index<usize> for Adjacency {
    type Output = [(u32, FlowEdgeKind)];

    fn index(&self, node: usize) -> &Self::Output {
        &self.edges[self.offsets[node] as usize..self.offsets[node + 1] as usize]
    }
}
