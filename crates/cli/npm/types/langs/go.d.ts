// Auto-generated from tree-sitter-go
/* eslint-disable */
/* prettier-ignore */
type goTypes = {"_expression":{"type":"_expression","named":true,"subtypes":[{"type":"binary_expression","named":true},{"type":"call_expression","named":true},{"type":"composite_literal","named":true},{"type":"false","named":true},{"type":"float_literal","named":true},{"type":"func_literal","named":true},{"type":"identifier","named":true},{"type":"imaginary_literal","named":true},{"type":"index_expression","named":true},{"type":"int_literal","named":true},{"type":"interpreted_string_literal","named":true},{"type":"iota","named":true},{"type":"nil","named":true},{"type":"parenthesized_expression","named":true},{"type":"raw_string_literal","named":true},{"type":"rune_literal","named":true},{"type":"selector_expression","named":true},{"type":"slice_expression","named":true},{"type":"true","named":true},{"type":"type_assertion_expression","named":true},{"type":"type_conversion_expression","named":true},{"type":"type_instantiation_expression","named":true},{"type":"unary_expression","named":true}]},"_simple_statement":{"type":"_simple_statement","named":true,"subtypes":[{"type":"assignment_statement","named":true},{"type":"dec_statement","named":true},{"type":"expression_statement","named":true},{"type":"inc_statement","named":true},{"type":"send_statement","named":true},{"type":"short_var_declaration","named":true}]},"_simple_type":{"type":"_simple_type","named":true,"subtypes":[{"type":"array_type","named":true},{"type":"channel_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"interface_type","named":true},{"type":"map_type","named":true},{"type":"negated_type","named":true},{"type":"pointer_type","named":true},{"type":"qualified_type","named":true},{"type":"slice_type","named":true},{"type":"struct_type","named":true},{"type":"type_identifier","named":true}]},"_statement":{"type":"_statement","named":true,"subtypes":[{"type":"_simple_statement","named":true},{"type":"block","named":true},{"type":"break_statement","named":true},{"type":"const_declaration","named":true},{"type":"continue_statement","named":true},{"type":"defer_statement","named":true},{"type":"empty_statement","named":true},{"type":"expression_switch_statement","named":true},{"type":"fallthrough_statement","named":true},{"type":"for_statement","named":true},{"type":"go_statement","named":true},{"type":"goto_statement","named":true},{"type":"if_statement","named":true},{"type":"labeled_statement","named":true},{"type":"return_statement","named":true},{"type":"select_statement","named":true},{"type":"type_declaration","named":true},{"type":"type_switch_statement","named":true},{"type":"var_declaration","named":true}]},"_type":{"type":"_type","named":true,"subtypes":[{"type":"_simple_type","named":true},{"type":"parenthesized_type","named":true}]},"argument_list":{"type":"argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_expression","named":true},{"type":"_type","named":true},{"type":"variadic_argument","named":true}]}},"array_type":{"type":"array_type","named":true,"fields":{"element":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"length":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"assignment_statement":{"type":"assignment_statement","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression_list","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression_list","named":true}]}}},"binary_expression":{"type":"binary_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"block":{"type":"block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true}]}},"break_statement":{"type":"break_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"label_name","named":true}]}},"call_expression":{"type":"call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"type_arguments":{"multiple":false,"required":false,"types":[{"type":"type_arguments","named":true}]}}},"channel_type":{"type":"channel_type","named":true,"fields":{"value":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"communication_case":{"type":"communication_case","named":true,"fields":{"communication":{"multiple":false,"required":true,"types":[{"type":"receive_statement","named":true},{"type":"send_statement","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true}]}},"composite_literal":{"type":"composite_literal","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"literal_value","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"array_type","named":true},{"type":"generic_type","named":true},{"type":"implicit_length_array_type","named":true},{"type":"map_type","named":true},{"type":"qualified_type","named":true},{"type":"slice_type","named":true},{"type":"struct_type","named":true},{"type":"type_identifier","named":true}]}}},"const_declaration":{"type":"const_declaration","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"const_spec","named":true}]}},"const_spec":{"type":"const_spec","named":true,"fields":{"name":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"_type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression_list","named":true}]}}},"continue_statement":{"type":"continue_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"label_name","named":true}]}},"dec_statement":{"type":"dec_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"default_case":{"type":"default_case","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true}]}},"defer_statement":{"type":"defer_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"dot":{"type":"dot","named":true,"fields":{}},"empty_statement":{"type":"empty_statement","named":true,"fields":{}},"expression_case":{"type":"expression_case","named":true,"fields":{"value":{"multiple":false,"required":true,"types":[{"type":"expression_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true}]}},"expression_list":{"type":"expression_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_expression","named":true}]}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"expression_switch_statement":{"type":"expression_switch_statement","named":true,"fields":{"initializer":{"multiple":false,"required":false,"types":[{"type":"_simple_statement","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"default_case","named":true},{"type":"expression_case","named":true}]}},"fallthrough_statement":{"type":"fallthrough_statement","named":true,"fields":{}},"field_declaration":{"type":"field_declaration","named":true,"fields":{"name":{"multiple":true,"required":false,"types":[{"type":"field_identifier","named":true}]},"tag":{"multiple":false,"required":false,"types":[{"type":"interpreted_string_literal","named":true},{"type":"raw_string_literal","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true},{"type":"generic_type","named":true},{"type":"qualified_type","named":true},{"type":"type_identifier","named":true}]}}},"field_declaration_list":{"type":"field_declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"field_declaration","named":true}]}},"for_clause":{"type":"for_clause","named":true,"fields":{"condition":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]},"initializer":{"multiple":false,"required":false,"types":[{"type":"_simple_statement","named":true}]},"update":{"multiple":false,"required":false,"types":[{"type":"_simple_statement","named":true}]}}},"for_statement":{"type":"for_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true},{"type":"for_clause","named":true},{"type":"range_clause","named":true}]}},"func_literal":{"type":"func_literal","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"result":{"multiple":false,"required":false,"types":[{"type":"_simple_type","named":true},{"type":"parameter_list","named":true}]}}},"function_declaration":{"type":"function_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"result":{"multiple":false,"required":false,"types":[{"type":"_simple_type","named":true},{"type":"parameter_list","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameter_list","named":true}]}}},"function_type":{"type":"function_type","named":true,"fields":{"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"result":{"multiple":false,"required":false,"types":[{"type":"_simple_type","named":true},{"type":"parameter_list","named":true}]}}},"generic_type":{"type":"generic_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"negated_type","named":true},{"type":"qualified_type","named":true},{"type":"type_identifier","named":true}]},"type_arguments":{"multiple":false,"required":true,"types":[{"type":"type_arguments","named":true}]}}},"go_statement":{"type":"go_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"goto_statement":{"type":"goto_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"label_name","named":true}]}},"if_statement":{"type":"if_statement","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"block","named":true},{"type":"if_statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"initializer":{"multiple":false,"required":false,"types":[{"type":"_simple_statement","named":true}]}}},"implicit_length_array_type":{"type":"implicit_length_array_type","named":true,"fields":{"element":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"import_declaration":{"type":"import_declaration","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"import_spec","named":true},{"type":"import_spec_list","named":true}]}},"import_spec":{"type":"import_spec","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"blank_identifier","named":true},{"type":"dot","named":true},{"type":"package_identifier","named":true}]},"path":{"multiple":false,"required":true,"types":[{"type":"interpreted_string_literal","named":true},{"type":"raw_string_literal","named":true}]}}},"import_spec_list":{"type":"import_spec_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"import_spec","named":true}]}},"inc_statement":{"type":"inc_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"index_expression":{"type":"index_expression","named":true,"fields":{"index":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"operand":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"interface_type":{"type":"interface_type","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"method_elem","named":true},{"type":"type_elem","named":true}]}},"interpreted_string_literal":{"type":"interpreted_string_literal","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true}]}},"keyed_element":{"type":"keyed_element","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"literal_element","named":true}]}},"labeled_statement":{"type":"labeled_statement","named":true,"fields":{"label":{"multiple":false,"required":true,"types":[{"type":"label_name","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"_statement","named":true}]}},"literal_element":{"type":"literal_element","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true},{"type":"literal_value","named":true}]}},"literal_value":{"type":"literal_value","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"keyed_element","named":true},{"type":"literal_element","named":true}]}},"map_type":{"type":"map_type","named":true,"fields":{"key":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"method_declaration":{"type":"method_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"receiver":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"result":{"multiple":false,"required":false,"types":[{"type":"_simple_type","named":true},{"type":"parameter_list","named":true}]}}},"method_elem":{"type":"method_elem","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"result":{"multiple":false,"required":false,"types":[{"type":"_simple_type","named":true},{"type":"parameter_list","named":true}]}}},"negated_type":{"type":"negated_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"package_clause":{"type":"package_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"package_identifier","named":true}]}},"parameter_declaration":{"type":"parameter_declaration","named":true,"fields":{"name":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"parameter_list":{"type":"parameter_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"parameter_declaration","named":true},{"type":"variadic_parameter_declaration","named":true}]}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"parenthesized_type":{"type":"parenthesized_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"pointer_type":{"type":"pointer_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"qualified_type":{"type":"qualified_type","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"package":{"multiple":false,"required":true,"types":[{"type":"package_identifier","named":true}]}}},"range_clause":{"type":"range_clause","named":true,"fields":{"left":{"multiple":false,"required":false,"types":[{"type":"expression_list","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"receive_statement":{"type":"receive_statement","named":true,"fields":{"left":{"multiple":false,"required":false,"types":[{"type":"expression_list","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"return_statement":{"type":"return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression_list","named":true}]}},"select_statement":{"type":"select_statement","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"communication_case","named":true},{"type":"default_case","named":true}]}},"selector_expression":{"type":"selector_expression","named":true,"fields":{"field":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true}]},"operand":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"send_statement":{"type":"send_statement","named":true,"fields":{"channel":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"short_var_declaration":{"type":"short_var_declaration","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression_list","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression_list","named":true}]}}},"slice_expression":{"type":"slice_expression","named":true,"fields":{"capacity":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]},"end":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]},"operand":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"start":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}}},"slice_type":{"type":"slice_type","named":true,"fields":{"element":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"source_file":{"type":"source_file","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"function_declaration","named":true},{"type":"import_declaration","named":true},{"type":"method_declaration","named":true},{"type":"package_clause","named":true}]}},"struct_type":{"type":"struct_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"field_declaration_list","named":true}]}},"type_alias":{"type":"type_alias","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"type_arguments":{"type":"type_arguments","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type_elem","named":true}]}},"type_assertion_expression":{"type":"type_assertion_expression","named":true,"fields":{"operand":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"type_case":{"type":"type_case","named":true,"fields":{"type":{"multiple":true,"required":true,"types":[{"type":"_type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true}]}},"type_constraint":{"type":"type_constraint","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true}]}},"type_conversion_expression":{"type":"type_conversion_expression","named":true,"fields":{"operand":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"type_declaration":{"type":"type_declaration","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"type_alias","named":true},{"type":"type_spec","named":true}]}},"type_elem":{"type":"type_elem","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true}]}},"type_instantiation_expression":{"type":"type_instantiation_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true}]}},"type_parameter_declaration":{"type":"type_parameter_declaration","named":true,"fields":{"name":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_constraint","named":true}]}}},"type_parameter_list":{"type":"type_parameter_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type_parameter_declaration","named":true}]}},"type_spec":{"type":"type_spec","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameter_list","named":true}]}}},"type_switch_statement":{"type":"type_switch_statement","named":true,"fields":{"alias":{"multiple":false,"required":false,"types":[{"type":"expression_list","named":true}]},"initializer":{"multiple":false,"required":false,"types":[{"type":"_simple_statement","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"default_case","named":true},{"type":"type_case","named":true}]}},"unary_expression":{"type":"unary_expression","named":true,"fields":{"operand":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"var_declaration":{"type":"var_declaration","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"var_spec","named":true},{"type":"var_spec_list","named":true}]}},"var_spec":{"type":"var_spec","named":true,"fields":{"name":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"_type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression_list","named":true}]}}},"var_spec_list":{"type":"var_spec_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"var_spec","named":true}]}},"variadic_argument":{"type":"variadic_argument","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"variadic_parameter_declaration":{"type":"variadic_parameter_declaration","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"blank_identifier":{"type":"blank_identifier","named":true},"comment":{"type":"comment","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"false":{"type":"false","named":true},"field_identifier":{"type":"field_identifier","named":true},"float_literal":{"type":"float_literal","named":true},"identifier":{"type":"identifier","named":true},"imaginary_literal":{"type":"imaginary_literal","named":true},"int_literal":{"type":"int_literal","named":true},"iota":{"type":"iota","named":true},"label_name":{"type":"label_name","named":true},"nil":{"type":"nil","named":true},"package_identifier":{"type":"package_identifier","named":true},"raw_string_literal":{"type":"raw_string_literal","named":true},"rune_literal":{"type":"rune_literal","named":true},"true":{"type":"true","named":true},"type_identifier":{"type":"type_identifier","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = goTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "dot"
  | "empty_statement"
  | "fallthrough_statement"
  | "blank_identifier"
  | "comment"
  | "escape_sequence"
  | "false"
  | "field_identifier"
  | "float_literal"
  | "identifier"
  | "imaginary_literal"
  | "int_literal"
  | "interpreted_string_literal_content"
  | "iota"
  | "label_name"
  | "nil"
  | "package_identifier"
  | "raw_string_literal_content"
  | "rune_literal"
  | "true"
  | "type_identifier"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `_expression`: `binary_expression`, `call_expression`, `composite_literal`, `false`, `float_literal`, `func_literal`, … */
  export type Expression =
    | "binary_expression"
    | "call_expression"
    | "composite_literal"
    | "false"
    | "float_literal"
    | "func_literal"
    | "identifier"
    | "imaginary_literal"
    | "index_expression"
    | "int_literal"
    | "interpreted_string_literal"
    | "iota"
    | "nil"
    | "parenthesized_expression"
    | "raw_string_literal"
    | "rune_literal"
    | "selector_expression"
    | "slice_expression"
    | "true"
    | "type_assertion_expression"
    | "type_conversion_expression"
    | "type_instantiation_expression"
    | "unary_expression";
  /** `_simple_statement`: `assignment_statement`, `dec_statement`, `expression_statement`, `inc_statement`, `send_statement`, `short_var_declaration` */
  export type SimpleStatement =
    | "assignment_statement"
    | "dec_statement"
    | "expression_statement"
    | "inc_statement"
    | "send_statement"
    | "short_var_declaration";
  /** `_simple_type`: `array_type`, `channel_type`, `function_type`, `generic_type`, `interface_type`, `map_type`, … */
  export type SimpleType =
    | "array_type"
    | "channel_type"
    | "function_type"
    | "generic_type"
    | "interface_type"
    | "map_type"
    | "negated_type"
    | "pointer_type"
    | "qualified_type"
    | "slice_type"
    | "struct_type"
    | "type_identifier";
  /** `_statement`: `assignment_statement`, `dec_statement`, `expression_statement`, `inc_statement`, `send_statement`, `short_var_declaration`, … */
  export type Statement =
    | Kind.SimpleStatement
    | "block"
    | "break_statement"
    | "const_declaration"
    | "continue_statement"
    | "defer_statement"
    | "empty_statement"
    | "expression_switch_statement"
    | "fallthrough_statement"
    | "for_statement"
    | "go_statement"
    | "goto_statement"
    | "if_statement"
    | "labeled_statement"
    | "return_statement"
    | "select_statement"
    | "type_declaration"
    | "type_switch_statement"
    | "var_declaration";
  /** `_type`: `array_type`, `channel_type`, `function_type`, `generic_type`, `interface_type`, `map_type`, … */
  export type Type = Kind.SimpleType | "parenthesized_type";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.argumentList()`: a `argument_list`.
   *
   * ```text
   * ( [variadic_argument [, variadic_argument…] [,]] )
   * ```
   */
  export interface ArgumentList {
    /** The children, in order. Each is one of `_expression`, `_type`, `variadic_argument` */
    children?: (Child<Kind.Expression | Kind.Type | "variadic_argument"> | Leaf | string)[];
  }
  /**
   * The input of `b.arrayType()`: a `array_type`.
   *
   * ```text
   * [ ‹length› ] ‹element›
   * ```
   */
  export interface ArrayType {
    /** `_type` */
    element: Child<Kind.Type> | Leaf | string;
    /** `_expression` */
    length: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.assignmentStatement()`: a `assignment_statement`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface AssignmentStatement {
    /** `expression_list` */
    left: Child<"expression_list">;
    /** `%=`, `&=`, `&^=`, `*=`, `+=`, `-=`, … */
    operator: "%=" | "&=" | "&^=" | "*=" | "+=" | "-=" | "/=" | "<<=" | "=" | ">>=" | "^=" | "|=";
    /** `expression_list` */
    right: Child<"expression_list">;
  }
  /**
   * The input of `b.binaryExpression()`: a `binary_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface BinaryExpression {
    /** `_expression` */
    left: Child<Kind.Expression> | Leaf | string;
    /** `!=`, `%`, `&`, `&&`, `&^`, `*`, … */
    operator:
      | "!="
      | "%"
      | "&"
      | "&&"
      | "&^"
      | "*"
      | "+"
      | "-"
      | "/"
      | "<"
      | "<<"
      | "<="
      | "=="
      | ">"
      | ">="
      | ">>"
      | "^"
      | "|"
      | "||";
    /** `_expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.block()`: a `block`.
   *
   * ```text
   * { [statement_list] }
   * ```
   */
  export interface Block {
    /** The children, in order. Each is `statement_list` */
    children?: Child<"statement_list">[];
  }
  /**
   * The input of `b.breakStatement()`: a `break_statement`.
   *
   * ```text
   * break [label_name]
   * ```
   */
  export interface BreakStatement {
    /** The children, in order. Each is `label_name` */
    children?: (Child<"label_name"> | Leaf | string)[];
  }
  /**
   * The input of `b.callExpression()`: a `call_expression`.
   *
   * ```text
   * (‹function› ‹arguments› | ‹function› [‹typeArguments›] ‹arguments›)
   * ```
   */
  export interface CallExpression {
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list">;
    /** `_expression` */
    function: Child<Kind.Expression> | Leaf | string;
    /** `type_arguments` */
    typeArguments?: Child<"type_arguments">;
  }
  /**
   * The input of `b.channelType()`: a `channel_type`.
   *
   * ```text
   * (chan ‹value› | chan <- ‹value› | <- chan ‹value›)
   * ```
   */
  export interface ChannelType {
    /** `_type` */
    value: Child<Kind.Type> | Leaf | string;
    /** Prints the `chan` keyword. */
    chan?: boolean;
  }
  /**
   * The input of `b.communicationCase()`: a `communication_case`.
   *
   * ```text
   * case ‹communication› : [statement_list]
   * ```
   */
  export interface CommunicationCase {
    /** One of `receive_statement`, `send_statement` */
    communication: Child<"receive_statement" | "send_statement">;
    /** The children, in order. Each is `statement_list` */
    children?: Child<"statement_list">[];
  }
  /**
   * The input of `b.compositeLiteral()`: a `composite_literal`.
   *
   * ```text
   * ‹type› ‹body›
   * ```
   */
  export interface CompositeLiteral {
    /** `literal_value`. Leave it out for an empty `literal_value`. */
    body?: Child<"literal_value">;
    /** One of `array_type`, `generic_type`, `implicit_length_array_type`, `map_type`, `qualified_type`, `slice_type`, … */
    type:
      | Child<
          | "array_type"
          | "generic_type"
          | "implicit_length_array_type"
          | "map_type"
          | "qualified_type"
          | "slice_type"
          | "struct_type"
          | "type_identifier"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.constDeclaration()`: a `const_declaration`.
   *
   * ```text
   * const (const_spec | ( [const_spec (‹text› | ; |  )…] ))
   * ```
   */
  export interface ConstDeclaration {
    /** The children, in order. Each is `const_spec` */
    children?: Child<"const_spec">[];
  }
  /**
   * The input of `b.constSpec()`: a `const_spec`.
   *
   * ```text
   * ‹name› [[‹type›] = ‹value›]
   * ```
   */
  export interface ConstSpec {
    /** `identifier`, or `,` */
    name: Many<Child<"identifier"> | Leaf | string | ",">;
    /** `_type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** `expression_list` */
    value?: Child<"expression_list">;
  }
  /**
   * The input of `b.continueStatement()`: a `continue_statement`.
   *
   * ```text
   * continue [label_name]
   * ```
   */
  export interface ContinueStatement {
    /** The children, in order. Each is `label_name` */
    children?: (Child<"label_name"> | Leaf | string)[];
  }
  /**
   * The input of `b.decStatement()`: a `dec_statement`.
   *
   * ```text
   * --
   * ```
   */
  export interface DecStatement {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.defaultCase()`: a `default_case`.
   *
   * ```text
   * default : [statement_list]
   * ```
   */
  export interface DefaultCase {
    /** The children, in order. Each is `statement_list` */
    children?: Child<"statement_list">[];
  }
  /**
   * The input of `b.deferStatement()`: a `defer_statement`.
   *
   * ```text
   * defer
   * ```
   */
  export interface DeferStatement {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.expressionCase()`: a `expression_case`.
   *
   * ```text
   * case ‹value› : [statement_list]
   * ```
   */
  export interface ExpressionCase {
    /** `expression_list` */
    value: Child<"expression_list">;
    /** The children, in order. Each is `statement_list` */
    children?: Child<"statement_list">[];
  }
  /**
   * The input of `b.expressionList()`: a `expression_list`.
   *
   * ```text
   * [,…]
   * ```
   */
  export interface ExpressionList {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /** The input of `b.expressionStatement()`: a `expression_statement`. */
  export interface ExpressionStatement {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.expressionSwitchStatement()`: a `expression_switch_statement`.
   *
   * ```text
   * switch [‹initializer› ;] [‹value›] { [(expression_case | default_case)…] }
   * ```
   */
  export interface ExpressionSwitchStatement {
    /** `_simple_statement` */
    initializer?: Child<Kind.SimpleStatement>;
    /** `_expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `default_case`, `expression_case` */
    children?: Child<"default_case" | "expression_case">[];
  }
  /**
   * The input of `b.fieldDeclaration()`: a `field_declaration`.
   *
   * ```text
   * (‹name› [, ‹name›…] ‹type› | [*] ‹type›) [‹tag›]
   * ```
   */
  export interface FieldDeclaration {
    /** `field_identifier` */
    name?: Many<Child<"field_identifier"> | Leaf | string>;
    /** One of `interpreted_string_literal`, `raw_string_literal` */
    tag?: Child<"interpreted_string_literal" | "raw_string_literal">;
    /** One of `_type`, `generic_type`, `qualified_type`, `type_identifier` */
    type: Child<Kind.Type | "generic_type" | "qualified_type" | "type_identifier"> | Leaf | string;
    /** Prints the `*` keyword. */
    "*"?: boolean;
  }
  /**
   * The input of `b.fieldDeclarationList()`: a `field_declaration_list`.
   *
   * ```text
   * { [field_declaration [(‹text› | ; |  ) field_declaration…] [‹text› | ; |  ]] }
   * ```
   */
  export interface FieldDeclarationList {
    /** The children, in order. Each is `field_declaration` */
    children?: Child<"field_declaration">[];
  }
  /**
   * The input of `b.forClause()`: a `for_clause`.
   *
   * ```text
   * [‹initializer›] ; [‹condition›] ; [‹update›]
   * ```
   */
  export interface ForClause {
    /** `_expression` */
    condition?: Child<Kind.Expression> | Leaf | string;
    /** `_simple_statement` */
    initializer?: Child<Kind.SimpleStatement>;
    /** `_simple_statement` */
    update?: Child<Kind.SimpleStatement>;
  }
  /**
   * The input of `b.forStatement()`: a `for_statement`.
   *
   * ```text
   * for [for_clause | range_clause] ‹body›
   * ```
   */
  export interface ForStatement {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** The children, in order. Each is one of `_expression`, `for_clause`, `range_clause` */
    children?: (Child<Kind.Expression | "for_clause" | "range_clause"> | Leaf | string)[];
  }
  /**
   * The input of `b.funcLiteral()`: a `func_literal`.
   *
   * ```text
   * func ‹parameters› [‹result›] ‹body›
   * ```
   */
  export interface FuncLiteral {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** One of `_simple_type`, `parameter_list`. Leave it out for an empty `parameter_list`. */
    result?: Child<Kind.SimpleType | "parameter_list"> | Leaf | string;
  }
  /**
   * The input of `b.functionDeclaration()`: a `function_declaration`.
   *
   * ```text
   * func ‹name› [‹typeParameters›] ‹parameters› [‹result›] [‹body›]
   * ```
   */
  export interface FunctionDeclaration {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** One of `_simple_type`, `parameter_list`. Leave it out for an empty `parameter_list`. */
    result?: Child<Kind.SimpleType | "parameter_list"> | Leaf | string;
    /** `type_parameter_list` */
    typeParameters?: Child<"type_parameter_list">;
  }
  /**
   * The input of `b.functionType()`: a `function_type`.
   *
   * ```text
   * func ‹parameters› [‹result›]
   * ```
   */
  export interface FunctionType {
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** One of `_simple_type`, `parameter_list`. Leave it out for an empty `parameter_list`. */
    result?: Child<Kind.SimpleType | "parameter_list"> | Leaf | string;
  }
  /**
   * The input of `b.genericType()`: a `generic_type`.
   *
   * ```text
   * ‹type› ‹typeArguments›
   * ```
   */
  export interface GenericType {
    /** One of `negated_type`, `qualified_type`, `type_identifier` */
    type: Child<"negated_type" | "qualified_type" | "type_identifier"> | Leaf | string;
    /** `type_arguments` */
    typeArguments: Child<"type_arguments">;
  }
  /**
   * The input of `b.goStatement()`: a `go_statement`.
   *
   * ```text
   * go
   * ```
   */
  export interface GoStatement {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.gotoStatement()`: a `goto_statement`.
   *
   * ```text
   * goto label_name
   * ```
   */
  export interface GotoStatement {
    /** The children, in order. Each is `label_name` */
    children: (Child<"label_name"> | Leaf | string)[];
  }
  /**
   * The input of `b.ifStatement()`: a `if_statement`.
   *
   * ```text
   * if [‹initializer› ;] ‹condition› ‹consequence› [else ‹alternative›]
   * ```
   */
  export interface IfStatement {
    /** One of `block`, `if_statement`. Leave it out for an empty `block`. */
    alternative?: Child<"block" | "if_statement">;
    /** `_expression` */
    condition: Child<Kind.Expression> | Leaf | string;
    /** `block`. Leave it out for an empty `block`. */
    consequence?: Child<"block">;
    /** `_simple_statement` */
    initializer?: Child<Kind.SimpleStatement>;
  }
  /**
   * The input of `b.implicitLengthArrayType()`: a `implicit_length_array_type`.
   *
   * ```text
   * [ ... ] ‹element›
   * ```
   */
  export interface ImplicitLengthArrayType {
    /** `_type` */
    element: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.importDeclaration()`: a `import_declaration`.
   *
   * ```text
   * import (import_spec | import_spec_list)
   * ```
   */
  export interface ImportDeclaration {
    /** The children, in order. Each is one of `import_spec`, `import_spec_list` */
    children?: Child<"import_spec" | "import_spec_list">[];
  }
  /**
   * The input of `b.importSpec()`: a `import_spec`.
   *
   * ```text
   * [‹name›] ‹path›
   * ```
   */
  export interface ImportSpec {
    /** One of `blank_identifier`, `dot`, `package_identifier` */
    name?: Child<"blank_identifier" | "dot" | "package_identifier"> | Leaf | string;
    /** One of `interpreted_string_literal`, `raw_string_literal` */
    path: Child<"interpreted_string_literal" | "raw_string_literal">;
  }
  /**
   * The input of `b.importSpecList()`: a `import_spec_list`.
   *
   * ```text
   * ( [import_spec [(‹text› | ; |  ) import_spec…] [‹text› | ; |  ]] )
   * ```
   */
  export interface ImportSpecList {
    /** The children, in order. Each is `import_spec` */
    children?: Child<"import_spec">[];
  }
  /**
   * The input of `b.incStatement()`: a `inc_statement`.
   *
   * ```text
   * ++
   * ```
   */
  export interface IncStatement {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.indexExpression()`: a `index_expression`.
   *
   * ```text
   * ‹operand› [ ‹index› ]
   * ```
   */
  export interface IndexExpression {
    /** `_expression` */
    index: Child<Kind.Expression> | Leaf | string;
    /** `_expression` */
    operand: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.interfaceType()`: a `interface_type`.
   *
   * ```text
   * interface { [(method_elem | type_elem) [(‹text› | ; |  ) (method_elem | type_elem)…] [‹text› | ; |  ]] }
   * ```
   */
  export interface InterfaceType {
    /** The children, in order. Each is one of `method_elem`, `type_elem` */
    children?: Child<"method_elem" | "type_elem">[];
  }
  /**
   * The input of `b.interpretedStringLiteral()`: a `interpreted_string_literal`.
   *
   * ```text
   * " [(interpreted_string_literal_content | escape_sequence)…] "
   * ```
   */
  export interface InterpretedStringLiteral {
    /** The children, in order. Each is one of `escape_sequence`, `interpreted_string_literal_content` */
    children?: (Child<"escape_sequence" | "interpreted_string_literal_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.keyedElement()`: a `keyed_element`.
   *
   * ```text
   * ‹key› : ‹value›
   * ```
   */
  export interface KeyedElement {
    /** `literal_element` */
    key: Child<"literal_element">;
    /** `literal_element` */
    value: Child<"literal_element">;
  }
  /**
   * The input of `b.labeledStatement()`: a `labeled_statement`.
   *
   * ```text
   * ‹label› :
   * ```
   */
  export interface LabeledStatement {
    /** `label_name` */
    label: Child<"label_name"> | Leaf | string;
    /** The children, in order. Each is `_statement` */
    children?: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.literalElement()`: a `literal_element`.
   *
   * ```text
   * literal_value
   * ```
   */
  export interface LiteralElement {
    /** The children, in order. Each is one of `_expression`, `literal_value` */
    children?: (Child<Kind.Expression | "literal_value"> | Leaf | string)[];
  }
  /**
   * The input of `b.literalValue()`: a `literal_value`.
   *
   * ```text
   * { [[(literal_element | keyed_element) [, (literal_element | keyed_element)…]] [,]] }
   * ```
   */
  export interface LiteralValue {
    /** The children, in order. Each is one of `keyed_element`, `literal_element` */
    children?: Child<"keyed_element" | "literal_element">[];
  }
  /**
   * The input of `b.mapType()`: a `map_type`.
   *
   * ```text
   * map [ ‹key› ] ‹value›
   * ```
   */
  export interface MapType {
    /** `_type` */
    key: Child<Kind.Type> | Leaf | string;
    /** `_type` */
    value: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.methodDeclaration()`: a `method_declaration`.
   *
   * ```text
   * func ‹receiver› ‹name› ‹parameters› [‹result›] [‹body›]
   * ```
   */
  export interface MethodDeclaration {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** `field_identifier` */
    name: Child<"field_identifier"> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    receiver?: Child<"parameter_list">;
    /** One of `_simple_type`, `parameter_list`. Leave it out for an empty `parameter_list`. */
    result?: Child<Kind.SimpleType | "parameter_list"> | Leaf | string;
  }
  /**
   * The input of `b.methodElem()`: a `method_elem`.
   *
   * ```text
   * ‹name› ‹parameters› [‹result›]
   * ```
   */
  export interface MethodElem {
    /** `field_identifier` */
    name: Child<"field_identifier"> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** One of `_simple_type`, `parameter_list`. Leave it out for an empty `parameter_list`. */
    result?: Child<Kind.SimpleType | "parameter_list"> | Leaf | string;
  }
  /**
   * The input of `b.negatedType()`: a `negated_type`.
   *
   * ```text
   * ~
   * ```
   */
  export interface NegatedType {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.packageClause()`: a `package_clause`.
   *
   * ```text
   * package package_identifier
   * ```
   */
  export interface PackageClause {
    /** The children, in order. Each is `package_identifier` */
    children: (Child<"package_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.parameterDeclaration()`: a `parameter_declaration`.
   *
   * ```text
   * [‹name› [, ‹name›…]] ‹type›
   * ```
   */
  export interface ParameterDeclaration {
    /** `identifier` */
    name?: Many<Child<"identifier"> | Leaf | string>;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.parameterList()`: a `parameter_list`.
   *
   * ```text
   * ( [[(parameter_declaration | variadic_parameter_declaration) [, (parameter_declaration | variadic_parameter_declaration)…]] [,]] )
   * ```
   */
  export interface ParameterList {
    /** The children, in order. Each is one of `parameter_declaration`, `variadic_parameter_declaration` */
    children?: Child<"parameter_declaration" | "variadic_parameter_declaration">[];
  }
  /**
   * The input of `b.parenthesizedExpression()`: a `parenthesized_expression`.
   *
   * ```text
   * ( )
   * ```
   */
  export interface ParenthesizedExpression {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.parenthesizedType()`: a `parenthesized_type`.
   *
   * ```text
   * ( )
   * ```
   */
  export interface ParenthesizedType {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.pointerType()`: a `pointer_type`.
   *
   * ```text
   * *
   * ```
   */
  export interface PointerType {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.qualifiedType()`: a `qualified_type`.
   *
   * ```text
   * ‹package› . ‹name›
   * ```
   */
  export interface QualifiedType {
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `package_identifier` */
    package: Child<"package_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.rangeClause()`: a `range_clause`.
   *
   * ```text
   * [‹left› (= | :=)] range ‹right›
   * ```
   */
  export interface RangeClause {
    /** `expression_list` */
    left?: Child<"expression_list">;
    /** `_expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.rawStringLiteral()`: a `raw_string_literal`.
   *
   * ```text
   * ` raw_string_literal_content `
   * ```
   */
  export interface RawStringLiteral {
    /** The children, in order. Each is `raw_string_literal_content` */
    children: (Child<"raw_string_literal_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.receiveStatement()`: a `receive_statement`.
   *
   * ```text
   * [‹left› (= | :=)] ‹right›
   * ```
   */
  export interface ReceiveStatement {
    /** `expression_list` */
    left?: Child<"expression_list">;
    /** `_expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.returnStatement()`: a `return_statement`.
   *
   * ```text
   * return [expression_list]
   * ```
   */
  export interface ReturnStatement {
    /** The children, in order. Each is `expression_list` */
    children?: Child<"expression_list">[];
  }
  /**
   * The input of `b.selectStatement()`: a `select_statement`.
   *
   * ```text
   * select { [(communication_case | default_case)…] }
   * ```
   */
  export interface SelectStatement {
    /** The children, in order. Each is one of `communication_case`, `default_case` */
    children?: Child<"communication_case" | "default_case">[];
  }
  /**
   * The input of `b.selectorExpression()`: a `selector_expression`.
   *
   * ```text
   * ‹operand› . ‹field›
   * ```
   */
  export interface SelectorExpression {
    /** `field_identifier` */
    field: Child<"field_identifier"> | Leaf | string;
    /** `_expression` */
    operand: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.sendStatement()`: a `send_statement`.
   *
   * ```text
   * ‹channel› <- ‹value›
   * ```
   */
  export interface SendStatement {
    /** `_expression` */
    channel: Child<Kind.Expression> | Leaf | string;
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.shortVarDeclaration()`: a `short_var_declaration`.
   *
   * ```text
   * ‹left› := ‹right›
   * ```
   */
  export interface ShortVarDeclaration {
    /** `expression_list` */
    left: Child<"expression_list">;
    /** `expression_list` */
    right: Child<"expression_list">;
  }
  /**
   * The input of `b.sliceExpression()`: a `slice_expression`.
   *
   * ```text
   * ‹operand› [ ([‹start›] : [‹end›] | [‹start›] : ‹end› : ‹capacity›) ]
   * ```
   */
  export interface SliceExpression {
    /** `_expression` */
    capacity?: Child<Kind.Expression> | Leaf | string;
    /** `_expression` */
    end?: Child<Kind.Expression> | Leaf | string;
    /** `_expression` */
    operand: Child<Kind.Expression> | Leaf | string;
    /** `_expression` */
    start?: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.sliceType()`: a `slice_type`.
   *
   * ```text
   * [ ] ‹element›
   * ```
   */
  export interface SliceType {
    /** `_type` */
    element: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.sourceFile()`: a `source_file`.
   *
   * ```text
   * [((‹text› | ; |  ) | (package_clause | function_declaration | method_declaration | import_declaration) (‹text› | ; |  ))…] [package_clause …
   * ```
   */
  export interface SourceFile {
    /** The children, in order. Each is one of `_statement`, `function_declaration`, `import_declaration`, `method_declaration`, `package_clause` */
    children?: (
      | Child<
          | Kind.Statement
          | "function_declaration"
          | "import_declaration"
          | "method_declaration"
          | "package_clause"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.statementList()`: a `statement_list`.
   *
   * ```text
   * ([(‹text› | ; |  )…] [(‹text› | ; |  ) [labeled_statement]] | labeled_statement)
   * ```
   */
  export interface StatementList {
    /** The children, in order. Each is `_statement` */
    children: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.structType()`: a `struct_type`.
   *
   * ```text
   * struct field_declaration_list
   * ```
   */
  export interface StructType {
    /** The children, in order. Each is `field_declaration_list` */
    children?: Child<"field_declaration_list">[];
  }
  /**
   * The input of `b.typeAlias()`: a `type_alias`.
   *
   * ```text
   * ‹name› [‹typeParameters›] = ‹type›
   * ```
   */
  export interface TypeAlias {
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `type_parameter_list` */
    typeParameters?: Child<"type_parameter_list">;
  }
  /**
   * The input of `b.typeArguments()`: a `type_arguments`.
   *
   * ```text
   * [ type_elem [, type_elem…] [,] ]
   * ```
   */
  export interface TypeArguments {
    /** The children, in order. Each is `type_elem` */
    children: Child<"type_elem">[];
  }
  /**
   * The input of `b.typeAssertionExpression()`: a `type_assertion_expression`.
   *
   * ```text
   * ‹operand› . ( ‹type› )
   * ```
   */
  export interface TypeAssertionExpression {
    /** `_expression` */
    operand: Child<Kind.Expression> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.typeCase()`: a `type_case`.
   *
   * ```text
   * case ‹type› : [statement_list]
   * ```
   */
  export interface TypeCase {
    /** `_type`, or `,` */
    type: Many<Child<Kind.Type> | Leaf | string | ",">;
    /** The children, in order. Each is `statement_list` */
    children?: Child<"statement_list">[];
  }
  /**
   * The input of `b.typeConstraint()`: a `type_constraint`.
   *
   * ```text
   * type_elem
   * ```
   */
  export interface TypeConstraint {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.typeConversionExpression()`: a `type_conversion_expression`.
   *
   * ```text
   * ‹type› ( ‹operand› [,] )
   * ```
   */
  export interface TypeConversionExpression {
    /** `_expression` */
    operand: Child<Kind.Expression> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.typeDeclaration()`: a `type_declaration`.
   *
   * ```text
   * type (type_spec | type_alias | ( [(type_spec | type_alias) [(‹text› | ; |  ) (type_spec | type_alias)…] [‹text› | ; |  ]] ))
   * ```
   */
  export interface TypeDeclaration {
    /** The children, in order. Each is one of `type_alias`, `type_spec` */
    children?: Child<"type_alias" | "type_spec">[];
  }
  /**
   * The input of `b.typeElem()`: a `type_elem`.
   *
   * ```text
   * [|…]
   * ```
   */
  export interface TypeElem {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.typeInstantiationExpression()`: a `type_instantiation_expression`.
   *
   * ```text
   * ‹type› [ [,…] [,] ]
   * ```
   */
  export interface TypeInstantiationExpression {
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.typeParameterDeclaration()`: a `type_parameter_declaration`.
   *
   * ```text
   * ‹name› [, ‹name›…] ‹type›
   * ```
   */
  export interface TypeParameterDeclaration {
    /** `identifier` */
    name: Many<Child<"identifier"> | Leaf | string>;
    /** `type_constraint` */
    type: Child<"type_constraint">;
  }
  /**
   * The input of `b.typeParameterList()`: a `type_parameter_list`.
   *
   * ```text
   * [ type_parameter_declaration [, type_parameter_declaration…] [,] ]
   * ```
   */
  export interface TypeParameterList {
    /** The children, in order. Each is `type_parameter_declaration` */
    children: Child<"type_parameter_declaration">[];
  }
  /**
   * The input of `b.typeSpec()`: a `type_spec`.
   *
   * ```text
   * ‹name› [‹typeParameters›] ‹type›
   * ```
   */
  export interface TypeSpec {
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `type_parameter_list` */
    typeParameters?: Child<"type_parameter_list">;
  }
  /**
   * The input of `b.typeSwitchStatement()`: a `type_switch_statement`.
   *
   * ```text
   * switch [‹initializer› ;] [‹alias› :=] ‹value› . ( type ) { [(type_case | default_case)…] }
   * ```
   */
  export interface TypeSwitchStatement {
    /** `expression_list` */
    alias?: Child<"expression_list">;
    /** `_simple_statement` */
    initializer?: Child<Kind.SimpleStatement>;
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `default_case`, `type_case` */
    children?: Child<"default_case" | "type_case">[];
  }
  /**
   * The input of `b.unaryExpression()`: a `unary_expression`.
   *
   * ```text
   * ‹operator› ‹operand›
   * ```
   */
  export interface UnaryExpression {
    /** `_expression` */
    operand: Child<Kind.Expression> | Leaf | string;
    /** `!`, `&`, `*`, `+`, `-`, `<-`, … */
    operator: "!" | "&" | "*" | "+" | "-" | "<-" | "^";
  }
  /**
   * The input of `b.varDeclaration()`: a `var_declaration`.
   *
   * ```text
   * var (var_spec | var_spec_list)
   * ```
   */
  export interface VarDeclaration {
    /** The children, in order. Each is one of `var_spec`, `var_spec_list` */
    children?: Child<"var_spec" | "var_spec_list">[];
  }
  /**
   * The input of `b.varSpec()`: a `var_spec`.
   *
   * ```text
   * ‹name› [, ‹name›…] (‹type› [= ‹value›] | = ‹value›)
   * ```
   */
  export interface VarSpec {
    /** `identifier` */
    name: Many<Child<"identifier"> | Leaf | string>;
    /** `_type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** `expression_list` */
    value?: Child<"expression_list">;
  }
  /**
   * The input of `b.varSpecList()`: a `var_spec_list`.
   *
   * ```text
   * ( [var_spec (‹text› | ; |  )…] )
   * ```
   */
  export interface VarSpecList {
    /** The children, in order. Each is `var_spec` */
    children?: Child<"var_spec">[];
  }
  /**
   * The input of `b.variadicArgument()`: a `variadic_argument`.
   *
   * ```text
   * ...
   * ```
   */
  export interface VariadicArgument {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.variadicParameterDeclaration()`: a `variadic_parameter_declaration`.
   *
   * ```text
   * [‹name›] ... ‹type›
   * ```
   */
  export interface VariadicParameterDeclaration {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `argument_list`.
   *
   * ```text
   * ( [variadic_argument [, variadic_argument…] [,]] )
   * ```
   *
   * Optional: `children`.
   */
  argumentList(
    input?:
      | Input.ArgumentList
      | (Child<Kind.Expression | Kind.Type | "variadic_argument"> | Leaf | string)[],
  ): Built<"argument_list">;
  /**
   * Builds a `array_type`.
   *
   * ```text
   * [ ‹length› ] ‹element›
   * ```
   *
   * Required: `element`, `length`.
   */
  arrayType(input: Input.ArrayType): Built<"array_type">;
  /**
   * Builds a `assignment_statement`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  assignmentStatement(input: Input.AssignmentStatement): Built<"assignment_statement">;
  /**
   * Builds a `binary_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  binaryExpression(input: Input.BinaryExpression): Built<"binary_expression">;
  /**
   * Builds a `block`.
   *
   * ```text
   * { [statement_list] }
   * ```
   *
   * Optional: `children`.
   */
  block(input?: Input.Block | Child<"statement_list">[]): Built<"block">;
  /**
   * Builds a `break_statement`.
   *
   * ```text
   * break [label_name]
   * ```
   *
   * Optional: `children`.
   */
  breakStatement(
    input?: Input.BreakStatement | (Child<"label_name"> | Leaf | string)[],
  ): Built<"break_statement">;
  /**
   * Builds a `call_expression`.
   *
   * ```text
   * (‹function› ‹arguments› | ‹function› [‹typeArguments›] ‹arguments›)
   * ```
   *
   * Required: `function`.
   * Optional: `arguments`, `typeArguments`.
   */
  callExpression(input: Input.CallExpression): Built<"call_expression">;
  /**
   * Builds a `channel_type`.
   *
   * ```text
   * (chan ‹value› | chan <- ‹value› | <- chan ‹value›)
   * ```
   *
   * Required: `value`.
   * Keywords: `chan`.
   */
  channelType(input: Input.ChannelType): Built<"channel_type">;
  /**
   * Builds a `communication_case`.
   *
   * ```text
   * case ‹communication› : [statement_list]
   * ```
   *
   * Required: `communication`.
   * Optional: `children`.
   */
  communicationCase(input: Input.CommunicationCase): Built<"communication_case">;
  /**
   * Builds a `composite_literal`.
   *
   * ```text
   * ‹type› ‹body›
   * ```
   *
   * Required: `type`.
   * Optional: `body`.
   */
  compositeLiteral(input: Input.CompositeLiteral): Built<"composite_literal">;
  /**
   * Builds a `const_declaration`.
   *
   * ```text
   * const (const_spec | ( [const_spec (‹text› | ; |  )…] ))
   * ```
   *
   * Optional: `children`.
   */
  constDeclaration(
    input?: Input.ConstDeclaration | Child<"const_spec">[],
  ): Built<"const_declaration">;
  /**
   * Builds a `const_spec`.
   *
   * ```text
   * ‹name› [[‹type›] = ‹value›]
   * ```
   *
   * Required: `name`.
   * Optional: `type`, `value`.
   */
  constSpec(input: Input.ConstSpec): Built<"const_spec">;
  /**
   * Builds a `continue_statement`.
   *
   * ```text
   * continue [label_name]
   * ```
   *
   * Optional: `children`.
   */
  continueStatement(
    input?: Input.ContinueStatement | (Child<"label_name"> | Leaf | string)[],
  ): Built<"continue_statement">;
  /**
   * Builds a `dec_statement`.
   *
   * ```text
   * --
   * ```
   *
   * Required: `children`.
   */
  decStatement(
    input: Input.DecStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"dec_statement">;
  /**
   * Builds a `default_case`.
   *
   * ```text
   * default : [statement_list]
   * ```
   *
   * Optional: `children`.
   */
  defaultCase(input?: Input.DefaultCase | Child<"statement_list">[]): Built<"default_case">;
  /**
   * Builds a `defer_statement`.
   *
   * ```text
   * defer
   * ```
   *
   * Required: `children`.
   */
  deferStatement(
    input: Input.DeferStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"defer_statement">;
  /**
   * A `dot`, from its text.
   *
   * ```text
   * .
   * ```
   */
  dot(text?: string): Built<"dot">;
  /**
   * A `empty_statement`, from its text.
   *
   * ```text
   * ;
   * ```
   */
  emptyStatement(text?: string): Built<"empty_statement">;
  /**
   * Builds a `expression_case`.
   *
   * ```text
   * case ‹value› : [statement_list]
   * ```
   *
   * Required: `value`.
   * Optional: `children`.
   */
  expressionCase(input: Input.ExpressionCase): Built<"expression_case">;
  /**
   * Builds a `expression_list`.
   *
   * ```text
   * [,…]
   * ```
   *
   * Required: `children`.
   */
  expressionList(
    input: Input.ExpressionList | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"expression_list">;
  /**
   * Builds a `expression_statement`.
   *
   * Required: `children`.
   */
  expressionStatement(
    input: Input.ExpressionStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"expression_statement">;
  /**
   * Builds a `expression_switch_statement`.
   *
   * ```text
   * switch [‹initializer› ;] [‹value›] { [(expression_case | default_case)…] }
   * ```
   *
   * Optional: `initializer`, `value`, `children`.
   */
  expressionSwitchStatement(
    input?: Input.ExpressionSwitchStatement | Child<"default_case" | "expression_case">[],
  ): Built<"expression_switch_statement">;
  /**
   * A `fallthrough_statement`, from its text.
   *
   * ```text
   * fallthrough
   * ```
   */
  fallthroughStatement(text?: string): Built<"fallthrough_statement">;
  /**
   * Builds a `field_declaration`.
   *
   * ```text
   * (‹name› [, ‹name›…] ‹type› | [*] ‹type›) [‹tag›]
   * ```
   *
   * Required: `type`.
   * Optional: `name`, `tag`.
   * Keywords: `*`.
   */
  fieldDeclaration(input: Input.FieldDeclaration): Built<"field_declaration">;
  /**
   * Builds a `field_declaration_list`.
   *
   * ```text
   * { [field_declaration [(‹text› | ; |  ) field_declaration…] [‹text› | ; |  ]] }
   * ```
   *
   * Optional: `children`.
   */
  fieldDeclarationList(
    input?: Input.FieldDeclarationList | Child<"field_declaration">[],
  ): Built<"field_declaration_list">;
  /**
   * Builds a `for_clause`.
   *
   * ```text
   * [‹initializer›] ; [‹condition›] ; [‹update›]
   * ```
   *
   * Optional: `condition`, `initializer`, `update`.
   */
  forClause(input?: Input.ForClause): Built<"for_clause">;
  /**
   * Builds a `for_statement`.
   *
   * ```text
   * for [for_clause | range_clause] ‹body›
   * ```
   *
   * Optional: `body`, `children`.
   */
  forStatement(
    input?:
      | Input.ForStatement
      | (Child<Kind.Expression | "for_clause" | "range_clause"> | Leaf | string)[],
  ): Built<"for_statement">;
  /**
   * Builds a `func_literal`.
   *
   * ```text
   * func ‹parameters› [‹result›] ‹body›
   * ```
   *
   * Optional: `body`, `parameters`, `result`.
   */
  funcLiteral(input?: Input.FuncLiteral): Built<"func_literal">;
  /**
   * Builds a `function_declaration`.
   *
   * ```text
   * func ‹name› [‹typeParameters›] ‹parameters› [‹result›] [‹body›]
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`, `result`, `typeParameters`.
   */
  functionDeclaration(input: Input.FunctionDeclaration): Built<"function_declaration">;
  /**
   * Builds a `function_type`.
   *
   * ```text
   * func ‹parameters› [‹result›]
   * ```
   *
   * Optional: `parameters`, `result`.
   */
  functionType(input?: Input.FunctionType): Built<"function_type">;
  /**
   * Builds a `generic_type`.
   *
   * ```text
   * ‹type› ‹typeArguments›
   * ```
   *
   * Required: `type`, `typeArguments`.
   */
  genericType(input: Input.GenericType): Built<"generic_type">;
  /**
   * Builds a `go_statement`.
   *
   * ```text
   * go
   * ```
   *
   * Required: `children`.
   */
  goStatement(
    input: Input.GoStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"go_statement">;
  /**
   * Builds a `goto_statement`.
   *
   * ```text
   * goto label_name
   * ```
   *
   * Required: `children`.
   */
  gotoStatement(
    input: Input.GotoStatement | (Child<"label_name"> | Leaf | string)[],
  ): Built<"goto_statement">;
  /**
   * Builds a `if_statement`.
   *
   * ```text
   * if [‹initializer› ;] ‹condition› ‹consequence› [else ‹alternative›]
   * ```
   *
   * Required: `condition`.
   * Optional: `alternative`, `consequence`, `initializer`.
   */
  ifStatement(input: Input.IfStatement): Built<"if_statement">;
  /**
   * Builds a `implicit_length_array_type`.
   *
   * ```text
   * [ ... ] ‹element›
   * ```
   *
   * Required: `element`.
   */
  implicitLengthArrayType(
    input: Input.ImplicitLengthArrayType,
  ): Built<"implicit_length_array_type">;
  /**
   * Builds a `import_declaration`.
   *
   * ```text
   * import (import_spec | import_spec_list)
   * ```
   *
   * Optional: `children`.
   */
  importDeclaration(
    input?: Input.ImportDeclaration | Child<"import_spec" | "import_spec_list">[],
  ): Built<"import_declaration">;
  /**
   * Builds a `import_spec`.
   *
   * ```text
   * [‹name›] ‹path›
   * ```
   *
   * Required: `path`.
   * Optional: `name`.
   */
  importSpec(input: Input.ImportSpec): Built<"import_spec">;
  /**
   * Builds a `import_spec_list`.
   *
   * ```text
   * ( [import_spec [(‹text› | ; |  ) import_spec…] [‹text› | ; |  ]] )
   * ```
   *
   * Optional: `children`.
   */
  importSpecList(input?: Input.ImportSpecList | Child<"import_spec">[]): Built<"import_spec_list">;
  /**
   * Builds a `inc_statement`.
   *
   * ```text
   * ++
   * ```
   *
   * Required: `children`.
   */
  incStatement(
    input: Input.IncStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"inc_statement">;
  /**
   * Builds a `index_expression`.
   *
   * ```text
   * ‹operand› [ ‹index› ]
   * ```
   *
   * Required: `index`, `operand`.
   */
  indexExpression(input: Input.IndexExpression): Built<"index_expression">;
  /**
   * Builds a `interface_type`.
   *
   * ```text
   * interface { [(method_elem | type_elem) [(‹text› | ; |  ) (method_elem | type_elem)…] [‹text› | ; |  ]] }
   * ```
   *
   * Optional: `children`.
   */
  interfaceType(
    input?: Input.InterfaceType | Child<"method_elem" | "type_elem">[],
  ): Built<"interface_type">;
  /**
   * Builds a `interpreted_string_literal`.
   *
   * ```text
   * " [(interpreted_string_literal_content | escape_sequence)…] "
   * ```
   *
   * Optional: `children`.
   */
  interpretedStringLiteral(
    input?:
      | Input.InterpretedStringLiteral
      | (Child<"escape_sequence" | "interpreted_string_literal_content"> | Leaf | string)[],
  ): Built<"interpreted_string_literal">;
  /**
   * Builds a `keyed_element`.
   *
   * ```text
   * ‹key› : ‹value›
   * ```
   *
   * Required: `key`, `value`.
   */
  keyedElement(input: Input.KeyedElement): Built<"keyed_element">;
  /**
   * Builds a `labeled_statement`.
   *
   * ```text
   * ‹label› :
   * ```
   *
   * Required: `label`.
   * Optional: `children`.
   */
  labeledStatement(input: Input.LabeledStatement): Built<"labeled_statement">;
  /**
   * Builds a `literal_element`.
   *
   * ```text
   * literal_value
   * ```
   *
   * Optional: `children`.
   */
  literalElement(
    input?: Input.LiteralElement | (Child<Kind.Expression | "literal_value"> | Leaf | string)[],
  ): Built<"literal_element">;
  /**
   * Builds a `literal_value`.
   *
   * ```text
   * { [[(literal_element | keyed_element) [, (literal_element | keyed_element)…]] [,]] }
   * ```
   *
   * Optional: `children`.
   */
  literalValue(
    input?: Input.LiteralValue | Child<"keyed_element" | "literal_element">[],
  ): Built<"literal_value">;
  /**
   * Builds a `map_type`.
   *
   * ```text
   * map [ ‹key› ] ‹value›
   * ```
   *
   * Required: `key`, `value`.
   */
  mapType(input: Input.MapType): Built<"map_type">;
  /**
   * Builds a `method_declaration`.
   *
   * ```text
   * func ‹receiver› ‹name› ‹parameters› [‹result›] [‹body›]
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`, `receiver`, `result`.
   */
  methodDeclaration(input: Input.MethodDeclaration): Built<"method_declaration">;
  /**
   * Builds a `method_elem`.
   *
   * ```text
   * ‹name› ‹parameters› [‹result›]
   * ```
   *
   * Required: `name`.
   * Optional: `parameters`, `result`.
   */
  methodElem(input: Input.MethodElem): Built<"method_elem">;
  /**
   * Builds a `negated_type`.
   *
   * ```text
   * ~
   * ```
   *
   * Required: `children`.
   */
  negatedType(
    input: Input.NegatedType | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"negated_type">;
  /**
   * Builds a `package_clause`.
   *
   * ```text
   * package package_identifier
   * ```
   *
   * Required: `children`.
   */
  packageClause(
    input: Input.PackageClause | (Child<"package_identifier"> | Leaf | string)[],
  ): Built<"package_clause">;
  /**
   * Builds a `parameter_declaration`.
   *
   * ```text
   * [‹name› [, ‹name›…]] ‹type›
   * ```
   *
   * Required: `type`.
   * Optional: `name`.
   */
  parameterDeclaration(input: Input.ParameterDeclaration): Built<"parameter_declaration">;
  /**
   * Builds a `parameter_list`.
   *
   * ```text
   * ( [[(parameter_declaration | variadic_parameter_declaration) [, (parameter_declaration | variadic_parameter_declaration)…]] [,]] )
   * ```
   *
   * Optional: `children`.
   */
  parameterList(
    input?:
      | Input.ParameterList
      | Child<"parameter_declaration" | "variadic_parameter_declaration">[],
  ): Built<"parameter_list">;
  /**
   * Builds a `parenthesized_expression`.
   *
   * ```text
   * ( )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedExpression(
    input: Input.ParenthesizedExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"parenthesized_expression">;
  /**
   * Builds a `parenthesized_type`.
   *
   * ```text
   * ( )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedType(
    input: Input.ParenthesizedType | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"parenthesized_type">;
  /**
   * Builds a `pointer_type`.
   *
   * ```text
   * *
   * ```
   *
   * Required: `children`.
   */
  pointerType(
    input: Input.PointerType | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"pointer_type">;
  /**
   * Builds a `qualified_type`.
   *
   * ```text
   * ‹package› . ‹name›
   * ```
   *
   * Required: `name`, `package`.
   */
  qualifiedType(input: Input.QualifiedType): Built<"qualified_type">;
  /**
   * Builds a `range_clause`.
   *
   * ```text
   * [‹left› (= | :=)] range ‹right›
   * ```
   *
   * Required: `right`.
   * Optional: `left`.
   */
  rangeClause(input: Input.RangeClause): Built<"range_clause">;
  /**
   * Builds a `raw_string_literal`.
   *
   * ```text
   * ` raw_string_literal_content `
   * ```
   *
   * Required: `children`.
   */
  rawStringLiteral(
    input: Input.RawStringLiteral | (Child<"raw_string_literal_content"> | Leaf | string)[],
  ): Built<"raw_string_literal">;
  /**
   * Builds a `receive_statement`.
   *
   * ```text
   * [‹left› (= | :=)] ‹right›
   * ```
   *
   * Required: `right`.
   * Optional: `left`.
   */
  receiveStatement(input: Input.ReceiveStatement): Built<"receive_statement">;
  /**
   * Builds a `return_statement`.
   *
   * ```text
   * return [expression_list]
   * ```
   *
   * Optional: `children`.
   */
  returnStatement(
    input?: Input.ReturnStatement | Child<"expression_list">[],
  ): Built<"return_statement">;
  /**
   * Builds a `select_statement`.
   *
   * ```text
   * select { [(communication_case | default_case)…] }
   * ```
   *
   * Optional: `children`.
   */
  selectStatement(
    input?: Input.SelectStatement | Child<"communication_case" | "default_case">[],
  ): Built<"select_statement">;
  /**
   * Builds a `selector_expression`.
   *
   * ```text
   * ‹operand› . ‹field›
   * ```
   *
   * Required: `field`, `operand`.
   */
  selectorExpression(input: Input.SelectorExpression): Built<"selector_expression">;
  /**
   * Builds a `send_statement`.
   *
   * ```text
   * ‹channel› <- ‹value›
   * ```
   *
   * Required: `channel`, `value`.
   */
  sendStatement(input: Input.SendStatement): Built<"send_statement">;
  /**
   * Builds a `short_var_declaration`.
   *
   * ```text
   * ‹left› := ‹right›
   * ```
   *
   * Required: `left`, `right`.
   */
  shortVarDeclaration(input: Input.ShortVarDeclaration): Built<"short_var_declaration">;
  /**
   * Builds a `slice_expression`.
   *
   * ```text
   * ‹operand› [ ([‹start›] : [‹end›] | [‹start›] : ‹end› : ‹capacity›) ]
   * ```
   *
   * Required: `operand`.
   * Optional: `capacity`, `end`, `start`.
   */
  sliceExpression(input: Input.SliceExpression): Built<"slice_expression">;
  /**
   * Builds a `slice_type`.
   *
   * ```text
   * [ ] ‹element›
   * ```
   *
   * Required: `element`.
   */
  sliceType(input: Input.SliceType): Built<"slice_type">;
  /**
   * Builds a `source_file`.
   *
   * ```text
   * [((‹text› | ; |  ) | (package_clause | function_declaration | method_declaration | import_declaration) (‹text› | ; |  ))…] [package_clause …
   * ```
   *
   * Optional: `children`.
   */
  sourceFile(
    input?:
      | Input.SourceFile
      | (
          | Child<
              | Kind.Statement
              | "function_declaration"
              | "import_declaration"
              | "method_declaration"
              | "package_clause"
            >
          | Leaf
          | string
        )[],
  ): Built<"source_file">;
  /**
   * Builds a `statement_list`.
   *
   * ```text
   * ([(‹text› | ; |  )…] [(‹text› | ; |  ) [labeled_statement]] | labeled_statement)
   * ```
   *
   * Required: `children`.
   */
  statementList(
    input: Input.StatementList | (Child<Kind.Statement> | Leaf | string)[],
  ): Built<"statement_list">;
  /**
   * Builds a `struct_type`.
   *
   * ```text
   * struct field_declaration_list
   * ```
   *
   * Optional: `children`.
   */
  structType(input?: Input.StructType | Child<"field_declaration_list">[]): Built<"struct_type">;
  /**
   * Builds a `type_alias`.
   *
   * ```text
   * ‹name› [‹typeParameters›] = ‹type›
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `typeParameters`.
   */
  typeAlias(input: Input.TypeAlias): Built<"type_alias">;
  /**
   * Builds a `type_arguments`.
   *
   * ```text
   * [ type_elem [, type_elem…] [,] ]
   * ```
   *
   * Required: `children`.
   */
  typeArguments(input: Input.TypeArguments | Child<"type_elem">[]): Built<"type_arguments">;
  /**
   * Builds a `type_assertion_expression`.
   *
   * ```text
   * ‹operand› . ( ‹type› )
   * ```
   *
   * Required: `operand`, `type`.
   */
  typeAssertionExpression(input: Input.TypeAssertionExpression): Built<"type_assertion_expression">;
  /**
   * Builds a `type_case`.
   *
   * ```text
   * case ‹type› : [statement_list]
   * ```
   *
   * Required: `type`.
   * Optional: `children`.
   */
  typeCase(input: Input.TypeCase): Built<"type_case">;
  /**
   * Builds a `type_constraint`.
   *
   * ```text
   * type_elem
   * ```
   *
   * Required: `children`.
   */
  typeConstraint(
    input: Input.TypeConstraint | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"type_constraint">;
  /**
   * Builds a `type_conversion_expression`.
   *
   * ```text
   * ‹type› ( ‹operand› [,] )
   * ```
   *
   * Required: `operand`, `type`.
   */
  typeConversionExpression(
    input: Input.TypeConversionExpression,
  ): Built<"type_conversion_expression">;
  /**
   * Builds a `type_declaration`.
   *
   * ```text
   * type (type_spec | type_alias | ( [(type_spec | type_alias) [(‹text› | ; |  ) (type_spec | type_alias)…] [‹text› | ; |  ]] ))
   * ```
   *
   * Optional: `children`.
   */
  typeDeclaration(
    input?: Input.TypeDeclaration | Child<"type_alias" | "type_spec">[],
  ): Built<"type_declaration">;
  /**
   * Builds a `type_elem`.
   *
   * ```text
   * [|…]
   * ```
   *
   * Required: `children`.
   */
  typeElem(input: Input.TypeElem | (Child<Kind.Type> | Leaf | string)[]): Built<"type_elem">;
  /**
   * Builds a `type_instantiation_expression`.
   *
   * ```text
   * ‹type› [ [,…] [,] ]
   * ```
   *
   * Required: `type`, `children`.
   */
  typeInstantiationExpression(
    input: Input.TypeInstantiationExpression,
  ): Built<"type_instantiation_expression">;
  /**
   * Builds a `type_parameter_declaration`.
   *
   * ```text
   * ‹name› [, ‹name›…] ‹type›
   * ```
   *
   * Required: `name`, `type`.
   */
  typeParameterDeclaration(
    input: Input.TypeParameterDeclaration,
  ): Built<"type_parameter_declaration">;
  /**
   * Builds a `type_parameter_list`.
   *
   * ```text
   * [ type_parameter_declaration [, type_parameter_declaration…] [,] ]
   * ```
   *
   * Required: `children`.
   */
  typeParameterList(
    input: Input.TypeParameterList | Child<"type_parameter_declaration">[],
  ): Built<"type_parameter_list">;
  /**
   * Builds a `type_spec`.
   *
   * ```text
   * ‹name› [‹typeParameters›] ‹type›
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `typeParameters`.
   */
  typeSpec(input: Input.TypeSpec): Built<"type_spec">;
  /**
   * Builds a `type_switch_statement`.
   *
   * ```text
   * switch [‹initializer› ;] [‹alias› :=] ‹value› . ( type ) { [(type_case | default_case)…] }
   * ```
   *
   * Required: `value`.
   * Optional: `alias`, `initializer`, `children`.
   */
  typeSwitchStatement(input: Input.TypeSwitchStatement): Built<"type_switch_statement">;
  /**
   * Builds a `unary_expression`.
   *
   * ```text
   * ‹operator› ‹operand›
   * ```
   *
   * Required: `operand`, `operator`.
   */
  unaryExpression(input: Input.UnaryExpression): Built<"unary_expression">;
  /**
   * Builds a `var_declaration`.
   *
   * ```text
   * var (var_spec | var_spec_list)
   * ```
   *
   * Optional: `children`.
   */
  varDeclaration(
    input?: Input.VarDeclaration | Child<"var_spec" | "var_spec_list">[],
  ): Built<"var_declaration">;
  /**
   * Builds a `var_spec`.
   *
   * ```text
   * ‹name› [, ‹name›…] (‹type› [= ‹value›] | = ‹value›)
   * ```
   *
   * Required: `name`.
   * Optional: `type`, `value`.
   */
  varSpec(input: Input.VarSpec): Built<"var_spec">;
  /**
   * Builds a `var_spec_list`.
   *
   * ```text
   * ( [var_spec (‹text› | ; |  )…] )
   * ```
   *
   * Optional: `children`.
   */
  varSpecList(input?: Input.VarSpecList | Child<"var_spec">[]): Built<"var_spec_list">;
  /**
   * Builds a `variadic_argument`.
   *
   * ```text
   * ...
   * ```
   *
   * Required: `children`.
   */
  variadicArgument(
    input: Input.VariadicArgument | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"variadic_argument">;
  /**
   * Builds a `variadic_parameter_declaration`.
   *
   * ```text
   * [‹name›] ... ‹type›
   * ```
   *
   * Required: `type`.
   * Optional: `name`.
   */
  variadicParameterDeclaration(
    input: Input.VariadicParameterDeclaration,
  ): Built<"variadic_parameter_declaration">;
  /**
   * A `blank_identifier`, from its text.
   *
   * ```text
   * _
   * ```
   */
  blankIdentifier(text?: string): Built<"blank_identifier">;
  /**
   * A `comment`, from its text.
   *
   * ```text
   * (// ‹text› | /* ‹text› /)
   * ```
   */
  comment(text?: string): Built<"comment">;
  /**
   * A `escape_sequence`, from its text.
   *
   * ```text
   * \ ‹text›
   * ```
   */
  escapeSequence(text?: string): Built<"escape_sequence">;
  /** A `false`, from its text. */
  false(text?: string): Built<"false">;
  /**
   * A `field_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  fieldIdentifier(text?: string): Built<"field_identifier">;
  /**
   * A `float_literal`, from its text.
   *
   * ```text
   * ((‹text› [[_] ‹text›…] . [‹text› [[_] ‹text›…]] [(e | E) [+ | -] ‹text› [[_] ‹text›…]] | ‹text› [[_] ‹text›…] (e | E) [+ | -] ‹text› [[_] ‹…
   * ```
   */
  floatLiteral(text?: string): Built<"float_literal">;
  /**
   * A `identifier`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  identifier(text?: string): Built<"identifier">;
  /**
   * A `imaginary_literal`, from its text.
   *
   * ```text
   * (‹text› [[_] ‹text›…] | (0 (b | B) [_] ‹text› [[_] ‹text›…] | (0 | ‹text› [[_] ‹text› [[_] ‹text›…]]) | 0 [o | O] [_] ‹text› [[_] ‹text›…] …
   * ```
   */
  imaginaryLiteral(text?: string): Built<"imaginary_literal">;
  /**
   * A `int_literal`, from its text.
   *
   * ```text
   * (0 (b | B) [_] ‹text› [[_] ‹text›…] | (0 | ‹text› [[_] ‹text› [[_] ‹text›…]]) | 0 [o | O] [_] ‹text› [[_] ‹text›…] | 0 (x | X) [_] ‹text› […
   * ```
   */
  intLiteral(text?: string): Built<"int_literal">;
  /**
   * A `interpreted_string_literal_content`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  interpretedStringLiteralContent(text?: string): Built<"interpreted_string_literal_content">;
  /** A `iota`, from its text. */
  iota(text?: string): Built<"iota">;
  /**
   * A `label_name`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  labelName(text?: string): Built<"label_name">;
  /** A `nil`, from its text. */
  nil(text?: string): Built<"nil">;
  /**
   * A `package_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  packageIdentifier(text?: string): Built<"package_identifier">;
  /**
   * A `raw_string_literal_content`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  rawStringLiteralContent(text?: string): Built<"raw_string_literal_content">;
  /**
   * A `rune_literal`, from its text.
   *
   * ```text
   * ' (‹text› | \ (x ‹text› ‹text› | ‹text› ‹text› ‹text› | u ‹text› ‹text› ‹text› ‹text› | U ‹text› ‹text› ‹text› ‹text› ‹text› ‹text› ‹text› …
   * ```
   */
  runeLiteral(text?: string): Built<"rune_literal">;
  /** A `true`, from its text. */
  true(text?: string): Built<"true">;
  /**
   * A `type_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  typeIdentifier(text?: string): Built<"type_identifier">;
}
