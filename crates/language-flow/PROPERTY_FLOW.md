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

## Left for later

- A member declared nowhere and reached through a subclass instance:
  `this.x = 1` in `A`'s constructor, read as `this.x` in `B extends A` (no
  declaration, two different owners). Needs "undeclared member of the
  nearest class that writes it".
- Typed parameters of an interface or type-literal type (`p: { x: T }`,
  `p: IStore`): no owner, so no key; linking through structural types needs
  the type checker.
- Computed keys (`o["p"]`, `o[k]`), private `#p` names, `Object.assign`,
  spreads into objects, destructuring reads (`const { p } = o`).
- Python attributes (`self.p = v`): Python's fact builder records no member
  accesses yet.
- No index: each hop scans the workspace's accesses with the same name.
