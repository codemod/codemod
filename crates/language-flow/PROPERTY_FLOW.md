# Property-level data flow (design note)

`dataflow(lang)` follows values through bindings, calls and returns. A value
written to a property (`this.p = v`) used to stop there: the `store` edge went
into the member node and nothing linked it to the places that read `.p`
again, so "where is this attribute set" was not one crawl.

This note says which property reads link to which stores. The code is
`src/properties.rs` (sites and hops) and `member_key` in `src/query.rs`
(what an access means).

## The rule: same member, or no edge

Every `o.p` access (read or write target) gets a **member key**, or none:

1. Resolve the receiver `o` with the same value origins go-to-definition uses
   for members (`member_definition`, T-291): `this` in a class method or
   field initializer (instance, or the class itself in a static member), a
   `const`/`let` bound to an object literal or a class, `new C()`, a binding
   typed `x: C`, a field typed `f: C`, a call whose workspace callees return
   one of those, through imports and re-exports.
2. Look the name up on what the receiver is, up the `extends` chain, the way
   `member_definition` does.
   - Exactly one declaration (a class field, a constructor parameter
     property, an object literal property): the key is that declaration.
   - No declaration, and the receiver is exactly one class instance, class
     or object literal: the key is (that owner, static or not, the name).
     This is plain JavaScript's `this.p = v` in a constructor.
   - Anything else gets no key: several declarations or owners (`a ?? b` of
     two classes), a getter/setter or method (running code, not a slot), a
     receiver that may be something unknown (a parameter with no declared
     type, an unresolved call, a function value, an array, a module
     namespace).

A read and a store are linked only when both have a key and the keys are
equal. Unknown or ambiguous means no edge; it never guesses by name. Two
classes with a `p` field, or an untyped `x.p`, stay unlinked.

## Stores and reads

Stores of a key:

- `o.p = v`: the member node that the `store` edge goes into.
- A class field initializer `p = init`: the field node.
- An object literal property `{ p: v }`: the value node.
- A constructor parameter property `constructor(private p: T)`: the
  parameter binding.

Reads of a key: every other `o.p` member node with that key (not the target
of a `store` edge).

## Where the hops are

They cross functions (and files), so they go with the cross-call lookups,
not with `sources`/`uses`, which stay in one function:

| Lookup | From | To | `via` |
| --- | --- | --- | --- |
| `calls` (with `uses`) | a stored value, or the store site itself | each read of the same key | `property` |
| `returns` (with `sources`) | a read `o.p` | each store site of the same key | `store` |

They have no `crossing`: the heap is not a call, so a crawl that went into a
callee can still follow them. `crawl([uses, calls], v)` reaches every
`this.p` read after `this.p = v`; `crawl([sources, returns], read)` reaches
every place `.p` is set and what was stored there.

With file scope (`single_file`) only the queried file's sites are scanned.

## JavaScript container elements

The same hops link stored values to reads of one container in a file. The
JS builder pins fresh literals and global `Map`/`WeakMap`/`Set` allocations
to lexical bindings or `this` slots (owning class, staticness, and name,
including `#private` names). Constructor assignments and `||=` / `??=`
can initialize an otherwise empty slot. Unsupported use of the container,
such as passing it to another function, aliasing it, or replacing it,
disables the slot. Built-in loads and stores are matched by container kind.
Keys, order, and lifetime aren't modeled: each read may see any stored value.

The builder indexes reads and stored values by slot, and nodes by their
slot sites. A hop touches only the opposite list of the matching slot;
it doesn't search the workspace or materialize every read/store pair.
Elements carried through arbitrary methods, aliases, imports or parameter
containers are not modeled.

## Python

Python's builder records every `obj.attr` as a member access, and declares
no members, so every key is `Undeclared`:

- Receivers: `self` (and `cls`) in a method and annotated bindings reach
  the class node through `annotations`; `Store()` is a call whose callee
  is only ever a class, which `member_owners` treats as `new Store()`.
  Python has one slot per name on a class and its instances, so a class
  owner is never static there (`bound_self`).
- Owner: the nearest class up the bases whose `class_fields` has the name
  (a `self.p = v` in any of its methods, or a class attribute), else the
  class itself (`writing_class`). So `self.label` in `Child(Store)`
  links to `Store.__init__`'s `self.label = name`. A name that is a
  method on that class gets no key.
- Stores also include class attributes (`p = 0` in the class body).

## Left for later

- JavaScript: a member declared nowhere and reached through a subclass
  instance: `this.x = 1` in `A`'s constructor, read as `this.x` in
  `B extends A`. `writing_class` does this for Python; JavaScript's
  `class_fields` would need its `this.x = v` targets too.
- Python: a subclass that also sets `p` keys its own accesses to itself, so
  a base-class method's `self.p` read misses the subclass's store.
  `setattr`/`getattr`, `__slots__`, dataclass fields as constructor
  parameters, and Protocol-typed receivers get no edge.
- Typed parameters of an interface or type-literal type (`p: { x: T }`,
  `p: IStore`): no owner, so no key; linking through structural types needs
  the type checker.
- Dynamic keys as specific property slots, `Object.assign`, spreads into
  objects, destructuring reads (`const { p } = o`).
- No index: each hop scans the workspace's accesses with the same name.
