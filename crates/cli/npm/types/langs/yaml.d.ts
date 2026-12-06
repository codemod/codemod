// Auto-generated from tree-sitter-yaml
/* eslint-disable */
/* prettier-ignore */
type yamlTypes = {"alias":{"type":"alias","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"alias_name","named":true}]}},"anchor":{"type":"anchor","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"anchor_name","named":true}]}},"block_mapping":{"type":"block_mapping","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"block_mapping_pair","named":true}]}},"block_mapping_pair":{"type":"block_mapping_pair","named":true,"fields":{"key":{"multiple":false,"required":false,"types":[{"type":"block_node","named":true},{"type":"flow_node","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"block_node","named":true},{"type":"flow_node","named":true}]}}},"block_node":{"type":"block_node","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"anchor","named":true},{"type":"block_mapping","named":true},{"type":"block_scalar","named":true},{"type":"block_sequence","named":true},{"type":"tag","named":true}]}},"block_scalar":{"type":"block_scalar","named":true,"fields":{}},"block_sequence":{"type":"block_sequence","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"block_sequence_item","named":true}]}},"block_sequence_item":{"type":"block_sequence_item","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"block_node","named":true},{"type":"flow_node","named":true}]}},"document":{"type":"document","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"block_node","named":true},{"type":"flow_node","named":true},{"type":"reserved_directive","named":true},{"type":"tag_directive","named":true},{"type":"yaml_directive","named":true}]}},"double_quote_scalar":{"type":"double_quote_scalar","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true}]}},"flow_mapping":{"type":"flow_mapping","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"flow_node","named":true},{"type":"flow_pair","named":true}]}},"flow_node":{"type":"flow_node","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"alias","named":true},{"type":"anchor","named":true},{"type":"double_quote_scalar","named":true},{"type":"flow_mapping","named":true},{"type":"flow_sequence","named":true},{"type":"plain_scalar","named":true},{"type":"single_quote_scalar","named":true},{"type":"tag","named":true}]}},"flow_pair":{"type":"flow_pair","named":true,"fields":{"key":{"multiple":false,"required":false,"types":[{"type":"flow_node","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"flow_node","named":true}]}}},"flow_sequence":{"type":"flow_sequence","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"flow_node","named":true},{"type":"flow_pair","named":true}]}},"plain_scalar":{"type":"plain_scalar","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"boolean_scalar","named":true},{"type":"float_scalar","named":true},{"type":"integer_scalar","named":true},{"type":"null_scalar","named":true},{"type":"string_scalar","named":true}]}},"reserved_directive":{"type":"reserved_directive","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"directive_name","named":true},{"type":"directive_parameter","named":true}]}},"single_quote_scalar":{"type":"single_quote_scalar","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true}]}},"stream":{"type":"stream","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"document","named":true}]}},"tag_directive":{"type":"tag_directive","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"tag_handle","named":true},{"type":"tag_prefix","named":true}]}},"yaml_directive":{"type":"yaml_directive","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"yaml_version","named":true}]}},"alias_name":{"type":"alias_name","named":true},"anchor_name":{"type":"anchor_name","named":true},"boolean_scalar":{"type":"boolean_scalar","named":true},"comment":{"type":"comment","named":true},"directive_name":{"type":"directive_name","named":true},"directive_parameter":{"type":"directive_parameter","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"float_scalar":{"type":"float_scalar","named":true},"integer_scalar":{"type":"integer_scalar","named":true},"null_scalar":{"type":"null_scalar","named":true},"string_scalar":{"type":"string_scalar","named":true},"tag":{"type":"tag","named":true},"tag_handle":{"type":"tag_handle","named":true},"tag_prefix":{"type":"tag_prefix","named":true},"yaml_version":{"type":"yaml_version","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = yamlTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "block_scalar"
  | "alias_name"
  | "anchor_name"
  | "boolean_scalar"
  | "comment"
  | "directive_name"
  | "directive_parameter"
  | "escape_sequence"
  | "float_scalar"
  | "integer_scalar"
  | "null_scalar"
  | "string_scalar"
  | "tag"
  | "tag_handle"
  | "tag_prefix"
  | "timestamp_scalar"
  | "yaml_version"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.alias()`: a `alias`.
   *
   * ```text
   * * alias_name
   * ```
   */
  export interface Alias {
    /** The children, in order. Each is `alias_name` */
    children: (Child<"alias_name"> | Leaf | string)[];
  }
  /**
   * The input of `b.anchor()`: a `anchor`.
   *
   * ```text
   * & anchor_name
   * ```
   */
  export interface Anchor {
    /** The children, in order. Each is `anchor_name` */
    children: (Child<"anchor_name"> | Leaf | string)[];
  }
  /**
   * The input of `b.blockMapping()`: a `block_mapping`.
   *
   * ```text
   * block_mapping_pair [block_mapping_pair…]
   * ```
   */
  export interface BlockMapping {
    /** The children, in order. Each is `block_mapping_pair` */
    children: Child<"block_mapping_pair">[];
  }
  /**
   * The input of `b.blockMappingPair()`: a `block_mapping_pair`.
   *
   * ```text
   * (? [‹key›] [: [‹value›]] | : [‹value›])
   * ```
   */
  export interface BlockMappingPair {
    /** One of `block_node`, `flow_node` */
    key?: Child<"block_node" | "flow_node">;
    /** One of `block_node`, `flow_node` */
    value?: Child<"block_node" | "flow_node">;
    /** Prints the `?` keyword. */
    "?"?: boolean;
  }
  /**
   * The input of `b.blockNode()`: a `block_node`.
   *
   * ```text
   * block_sequence
   * ```
   */
  export interface BlockNode {
    /** The children, in order. Each is one of `anchor`, `block_mapping`, `block_scalar`, `block_sequence`, `tag` */
    children: (
      | Child<"anchor" | "block_mapping" | "block_scalar" | "block_sequence" | "tag">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.blockSequence()`: a `block_sequence`.
   *
   * ```text
   * block_sequence_item [block_sequence_item…]
   * ```
   */
  export interface BlockSequence {
    /** The children, in order. Each is `block_sequence_item` */
    children: Child<"block_sequence_item">[];
  }
  /**
   * The input of `b.blockSequenceItem()`: a `block_sequence_item`.
   *
   * ```text
   * - [block_node | flow_node]
   * ```
   */
  export interface BlockSequenceItem {
    /** The children, in order. Each is one of `block_node`, `flow_node` */
    children?: Child<"block_node" | "flow_node">[];
  }
  /**
   * The input of `b.document()`: a `document`.
   *
   * ```text
   * ((block_node | flow_node) | block_node)
   * ```
   */
  export interface Document {
    /** The children, in order. Each is one of `block_node`, `flow_node`, `reserved_directive`, `tag_directive`, `yaml_directive` */
    children?: Child<
      "block_node" | "flow_node" | "reserved_directive" | "tag_directive" | "yaml_directive"
    >[];
  }
  /**
   * The input of `b.doubleQuoteScalar()`: a `double_quote_scalar`.
   *
   * ```text
   * " [escape_sequence…] [escape_sequence] [(escape_sequence | escape_sequence [escape_sequence…] [escape_sequence])…] "
   * ```
   */
  export interface DoubleQuoteScalar {
    /** The children, in order. Each is `escape_sequence` */
    children?: (Child<"escape_sequence"> | Leaf | string)[];
  }
  /**
   * The input of `b.flowMapping()`: a `flow_mapping`.
   *
   * ```text
   * { [flow_pair [,…] [,]] }
   * ```
   */
  export interface FlowMapping {
    /** The children, in order. Each is one of `flow_node`, `flow_pair` */
    children?: Child<"flow_node" | "flow_pair">[];
  }
  /**
   * The input of `b.flowNode()`: a `flow_node`.
   *
   * ```text
   * (flow_sequence | (anchor [tag] | tag [anchor]) flow_sequence)
   * ```
   */
  export interface FlowNode {
    /** The children, in order. Each is one of `alias`, `anchor`, `double_quote_scalar`, `flow_mapping`, `flow_sequence`, `plain_scalar`, … */
    children: (
      | Child<
          | "alias"
          | "anchor"
          | "double_quote_scalar"
          | "flow_mapping"
          | "flow_sequence"
          | "plain_scalar"
          | "single_quote_scalar"
          | "tag"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.flowPair()`: a `flow_pair`.
   *
   * ```text
   * ? [‹key› : [‹value›]]
   * ```
   */
  export interface FlowPair {
    /** `flow_node` */
    key?: Child<"flow_node">;
    /** `flow_node` */
    value?: Child<"flow_node">;
  }
  /**
   * The input of `b.flowSequence()`: a `flow_sequence`.
   *
   * ```text
   * [ [flow_pair [,…] [,]] ]
   * ```
   */
  export interface FlowSequence {
    /** The children, in order. Each is one of `flow_node`, `flow_pair` */
    children?: Child<"flow_node" | "flow_pair">[];
  }
  /**
   * The input of `b.plainScalar()`: a `plain_scalar`.
   *
   * ```text
   * (null_scalar | boolean_scalar | integer_scalar | float_scalar | timestamp_scalar | string_scalar)
   * ```
   */
  export interface PlainScalar {
    /** The children, in order. Each is one of `boolean_scalar`, `float_scalar`, `integer_scalar`, `null_scalar`, `string_scalar`, `timestamp_scalar` */
    children: (
      | Child<
          | "boolean_scalar"
          | "float_scalar"
          | "integer_scalar"
          | "null_scalar"
          | "string_scalar"
          | "timestamp_scalar"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.reservedDirective()`: a `reserved_directive`.
   *
   * ```text
   * directive_name [directive_parameter…]
   * ```
   */
  export interface ReservedDirective {
    /** The children, in order. Each is one of `directive_name`, `directive_parameter` */
    children: (Child<"directive_name" | "directive_parameter"> | Leaf | string)[];
  }
  /**
   * The input of `b.singleQuoteScalar()`: a `single_quote_scalar`.
   *
   * ```text
   * ' [escape_sequence…] [escape_sequence [escape_sequence…]…] '
   * ```
   */
  export interface SingleQuoteScalar {
    /** The children, in order. Each is `escape_sequence` */
    children?: (Child<"escape_sequence"> | Leaf | string)[];
  }
  /**
   * The input of `b.stream()`: a `stream`.
   *
   * ```text
   * [document [document [document [document]]]]
   * ```
   */
  export interface Stream {
    /** The children, in order. Each is `document` */
    children?: Child<"document">[];
  }
  /**
   * The input of `b.tagDirective()`: a `tag_directive`.
   *
   * ```text
   * tag_handle tag_prefix
   * ```
   */
  export interface TagDirective {
    /** The children, in order. Each is one of `tag_handle`, `tag_prefix` */
    children: (Child<"tag_handle" | "tag_prefix"> | Leaf | string)[];
  }
  /**
   * The input of `b.yamlDirective()`: a `yaml_directive`.
   *
   * ```text
   * yaml_version
   * ```
   */
  export interface YamlDirective {
    /** The children, in order. Each is `yaml_version` */
    children: (Child<"yaml_version"> | Leaf | string)[];
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `alias`.
   *
   * ```text
   * * alias_name
   * ```
   *
   * Required: `children`.
   */
  alias(input: Input.Alias | (Child<"alias_name"> | Leaf | string)[]): Built<"alias">;
  /**
   * Builds a `anchor`.
   *
   * ```text
   * & anchor_name
   * ```
   *
   * Required: `children`.
   */
  anchor(input: Input.Anchor | (Child<"anchor_name"> | Leaf | string)[]): Built<"anchor">;
  /**
   * Builds a `block_mapping`.
   *
   * ```text
   * block_mapping_pair [block_mapping_pair…]
   * ```
   *
   * Required: `children`.
   */
  blockMapping(input: Input.BlockMapping | Child<"block_mapping_pair">[]): Built<"block_mapping">;
  /**
   * Builds a `block_mapping_pair`.
   *
   * ```text
   * (? [‹key›] [: [‹value›]] | : [‹value›])
   * ```
   *
   * Optional: `key`, `value`.
   * Keywords: `?`.
   */
  blockMappingPair(input?: Input.BlockMappingPair): Built<"block_mapping_pair">;
  /**
   * Builds a `block_node`.
   *
   * ```text
   * block_sequence
   * ```
   *
   * Required: `children`.
   */
  blockNode(
    input:
      | Input.BlockNode
      | (
          | Child<"anchor" | "block_mapping" | "block_scalar" | "block_sequence" | "tag">
          | Leaf
          | string
        )[],
  ): Built<"block_node">;
  /**
   * A `block_scalar`, from its text.
   *
   * ```text
   * (| | >)
   * ```
   */
  blockScalar(text?: string): Built<"block_scalar">;
  /**
   * Builds a `block_sequence`.
   *
   * ```text
   * block_sequence_item [block_sequence_item…]
   * ```
   *
   * Required: `children`.
   */
  blockSequence(
    input: Input.BlockSequence | Child<"block_sequence_item">[],
  ): Built<"block_sequence">;
  /**
   * Builds a `block_sequence_item`.
   *
   * ```text
   * - [block_node | flow_node]
   * ```
   *
   * Optional: `children`.
   */
  blockSequenceItem(
    input?: Input.BlockSequenceItem | Child<"block_node" | "flow_node">[],
  ): Built<"block_sequence_item">;
  /**
   * Builds a `document`.
   *
   * ```text
   * ((block_node | flow_node) | block_node)
   * ```
   *
   * Optional: `children`.
   */
  document(
    input?:
      | Input.Document
      | Child<
          "block_node" | "flow_node" | "reserved_directive" | "tag_directive" | "yaml_directive"
        >[],
  ): Built<"document">;
  /**
   * Builds a `double_quote_scalar`.
   *
   * ```text
   * " [escape_sequence…] [escape_sequence] [(escape_sequence | escape_sequence [escape_sequence…] [escape_sequence])…] "
   * ```
   *
   * Optional: `children`.
   */
  doubleQuoteScalar(
    input?: Input.DoubleQuoteScalar | (Child<"escape_sequence"> | Leaf | string)[],
  ): Built<"double_quote_scalar">;
  /**
   * Builds a `flow_mapping`.
   *
   * ```text
   * { [flow_pair [,…] [,]] }
   * ```
   *
   * Optional: `children`.
   */
  flowMapping(
    input?: Input.FlowMapping | Child<"flow_node" | "flow_pair">[],
  ): Built<"flow_mapping">;
  /**
   * Builds a `flow_node`.
   *
   * ```text
   * (flow_sequence | (anchor [tag] | tag [anchor]) flow_sequence)
   * ```
   *
   * Required: `children`.
   */
  flowNode(
    input:
      | Input.FlowNode
      | (
          | Child<
              | "alias"
              | "anchor"
              | "double_quote_scalar"
              | "flow_mapping"
              | "flow_sequence"
              | "plain_scalar"
              | "single_quote_scalar"
              | "tag"
            >
          | Leaf
          | string
        )[],
  ): Built<"flow_node">;
  /**
   * Builds a `flow_pair`.
   *
   * ```text
   * ? [‹key› : [‹value›]]
   * ```
   *
   * Optional: `key`, `value`.
   */
  flowPair(input?: Input.FlowPair): Built<"flow_pair">;
  /**
   * Builds a `flow_sequence`.
   *
   * ```text
   * [ [flow_pair [,…] [,]] ]
   * ```
   *
   * Optional: `children`.
   */
  flowSequence(
    input?: Input.FlowSequence | Child<"flow_node" | "flow_pair">[],
  ): Built<"flow_sequence">;
  /**
   * Builds a `plain_scalar`.
   *
   * ```text
   * (null_scalar | boolean_scalar | integer_scalar | float_scalar | timestamp_scalar | string_scalar)
   * ```
   *
   * Required: `children`.
   */
  plainScalar(
    input:
      | Input.PlainScalar
      | (
          | Child<
              | "boolean_scalar"
              | "float_scalar"
              | "integer_scalar"
              | "null_scalar"
              | "string_scalar"
              | "timestamp_scalar"
            >
          | Leaf
          | string
        )[],
  ): Built<"plain_scalar">;
  /**
   * Builds a `reserved_directive`.
   *
   * ```text
   * directive_name [directive_parameter…]
   * ```
   *
   * Required: `children`.
   */
  reservedDirective(
    input:
      | Input.ReservedDirective
      | (Child<"directive_name" | "directive_parameter"> | Leaf | string)[],
  ): Built<"reserved_directive">;
  /**
   * Builds a `single_quote_scalar`.
   *
   * ```text
   * ' [escape_sequence…] [escape_sequence [escape_sequence…]…] '
   * ```
   *
   * Optional: `children`.
   */
  singleQuoteScalar(
    input?: Input.SingleQuoteScalar | (Child<"escape_sequence"> | Leaf | string)[],
  ): Built<"single_quote_scalar">;
  /**
   * Builds a `stream`.
   *
   * ```text
   * [document [document [document [document]]]]
   * ```
   *
   * Optional: `children`.
   */
  stream(input?: Input.Stream | Child<"document">[]): Built<"stream">;
  /**
   * Builds a `tag_directive`.
   *
   * ```text
   * tag_handle tag_prefix
   * ```
   *
   * Required: `children`.
   */
  tagDirective(
    input: Input.TagDirective | (Child<"tag_handle" | "tag_prefix"> | Leaf | string)[],
  ): Built<"tag_directive">;
  /**
   * Builds a `yaml_directive`.
   *
   * ```text
   * yaml_version
   * ```
   *
   * Required: `children`.
   */
  yamlDirective(
    input: Input.YamlDirective | (Child<"yaml_version"> | Leaf | string)[],
  ): Built<"yaml_directive">;
  /** A `alias_name`, from its text. */
  aliasName(text?: string): Built<"alias_name">;
  /** A `anchor_name`, from its text. */
  anchorName(text?: string): Built<"anchor_name">;
  /** A `boolean_scalar`, from its text. */
  booleanScalar(text?: string): Built<"boolean_scalar">;
  /** A `comment`, from its text. */
  comment(text?: string): Built<"comment">;
  /** A `directive_name`, from its text. */
  directiveName(text?: string): Built<"directive_name">;
  /** A `directive_parameter`, from its text. */
  directiveParameter(text?: string): Built<"directive_parameter">;
  /** A `escape_sequence`, from its text. */
  escapeSequence(text?: string): Built<"escape_sequence">;
  /** A `float_scalar`, from its text. */
  floatScalar(text?: string): Built<"float_scalar">;
  /** A `integer_scalar`, from its text. */
  integerScalar(text?: string): Built<"integer_scalar">;
  /** A `null_scalar`, from its text. */
  nullScalar(text?: string): Built<"null_scalar">;
  /** A `string_scalar`, from its text. */
  stringScalar(text?: string): Built<"string_scalar">;
  /** A `tag`, from its text. */
  tag(text?: string): Built<"tag">;
  /** A `tag_handle`, from its text. */
  tagHandle(text?: string): Built<"tag_handle">;
  /** A `tag_prefix`, from its text. */
  tagPrefix(text?: string): Built<"tag_prefix">;
  /** A `timestamp_scalar`, from its text. */
  timestampScalar(text?: string): Built<"timestamp_scalar">;
  /** A `yaml_version`, from its text. */
  yamlVersion(text?: string): Built<"yaml_version">;
}
