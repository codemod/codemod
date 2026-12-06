// Auto-generated from tree-sitter-rust
/* eslint-disable */
/* prettier-ignore */
type rustTypes = {"_declaration_statement":{"type":"_declaration_statement","named":true,"subtypes":[{"type":"associated_type","named":true},{"type":"attribute_item","named":true},{"type":"const_item","named":true},{"type":"empty_statement","named":true},{"type":"enum_item","named":true},{"type":"extern_crate_declaration","named":true},{"type":"foreign_mod_item","named":true},{"type":"function_item","named":true},{"type":"function_signature_item","named":true},{"type":"impl_item","named":true},{"type":"inner_attribute_item","named":true},{"type":"let_declaration","named":true},{"type":"macro_definition","named":true},{"type":"macro_invocation","named":true},{"type":"mod_item","named":true},{"type":"static_item","named":true},{"type":"struct_item","named":true},{"type":"trait_item","named":true},{"type":"type_item","named":true},{"type":"union_item","named":true},{"type":"use_declaration","named":true}]},"_expression":{"type":"_expression","named":true,"subtypes":[{"type":"_literal","named":true},{"type":"array_expression","named":true},{"type":"assignment_expression","named":true},{"type":"async_block","named":true},{"type":"await_expression","named":true},{"type":"binary_expression","named":true},{"type":"block","named":true},{"type":"break_expression","named":true},{"type":"call_expression","named":true},{"type":"closure_expression","named":true},{"type":"compound_assignment_expr","named":true},{"type":"const_block","named":true},{"type":"continue_expression","named":true},{"type":"field_expression","named":true},{"type":"for_expression","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"if_expression","named":true},{"type":"index_expression","named":true},{"type":"loop_expression","named":true},{"type":"macro_invocation","named":true},{"type":"match_expression","named":true},{"type":"metavariable","named":true},{"type":"parenthesized_expression","named":true},{"type":"range_expression","named":true},{"type":"reference_expression","named":true},{"type":"return_expression","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"struct_expression","named":true},{"type":"try_block","named":true},{"type":"try_expression","named":true},{"type":"tuple_expression","named":true},{"type":"type_cast_expression","named":true},{"type":"unary_expression","named":true},{"type":"unit_expression","named":true},{"type":"unsafe_block","named":true},{"type":"while_expression","named":true},{"type":"yield_expression","named":true}]},"_literal":{"type":"_literal","named":true,"subtypes":[{"type":"boolean_literal","named":true},{"type":"char_literal","named":true},{"type":"float_literal","named":true},{"type":"integer_literal","named":true},{"type":"raw_string_literal","named":true},{"type":"string_literal","named":true}]},"_literal_pattern":{"type":"_literal_pattern","named":true,"subtypes":[{"type":"boolean_literal","named":true},{"type":"char_literal","named":true},{"type":"float_literal","named":true},{"type":"integer_literal","named":true},{"type":"negative_literal","named":true},{"type":"raw_string_literal","named":true},{"type":"string_literal","named":true}]},"_pattern":{"type":"_pattern","named":true,"subtypes":[{"type":"_literal_pattern","named":true},{"type":"captured_pattern","named":true},{"type":"const_block","named":true},{"type":"identifier","named":true},{"type":"macro_invocation","named":true},{"type":"mut_pattern","named":true},{"type":"or_pattern","named":true},{"type":"range_pattern","named":true},{"type":"ref_pattern","named":true},{"type":"reference_pattern","named":true},{"type":"remaining_field_pattern","named":true},{"type":"scoped_identifier","named":true},{"type":"slice_pattern","named":true},{"type":"struct_pattern","named":true},{"type":"tuple_pattern","named":true},{"type":"tuple_struct_pattern","named":true}]},"_type":{"type":"_type","named":true,"subtypes":[{"type":"abstract_type","named":true},{"type":"array_type","named":true},{"type":"bounded_type","named":true},{"type":"dynamic_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"macro_invocation","named":true},{"type":"metavariable","named":true},{"type":"never_type","named":true},{"type":"pointer_type","named":true},{"type":"primitive_type","named":true},{"type":"reference_type","named":true},{"type":"removed_trait_bound","named":true},{"type":"scoped_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"unit_type","named":true}]},"abstract_type":{"type":"abstract_type","named":true,"fields":{"trait":{"multiple":false,"required":true,"types":[{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"removed_trait_bound","named":true},{"type":"scoped_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"arguments":{"type":"arguments","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_expression","named":true},{"type":"attribute_item","named":true}]}},"array_expression":{"type":"array_expression","named":true,"fields":{"length":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"_expression","named":true},{"type":"attribute_item","named":true}]}},"array_type":{"type":"array_type","named":true,"fields":{"element":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"length":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}}},"assignment_expression":{"type":"assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"associated_type":{"type":"associated_type","named":true,"fields":{"bounds":{"multiple":false,"required":false,"types":[{"type":"trait_bounds","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"where_clause","named":true}]}},"async_block":{"type":"async_block","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"attribute":{"type":"attribute","named":true,"fields":{"arguments":{"multiple":false,"required":false,"types":[{"type":"token_tree","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"super","named":true}]}},"attribute_item":{"type":"attribute_item","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"attribute","named":true}]}},"await_expression":{"type":"await_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"base_field_initializer":{"type":"base_field_initializer","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"binary_expression":{"type":"binary_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"block":{"type":"block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_declaration_statement","named":true},{"type":"_expression","named":true},{"type":"expression_statement","named":true},{"type":"label","named":true}]}},"block_comment":{"type":"block_comment","named":true,"fields":{"doc":{"multiple":false,"required":false,"types":[{"type":"doc_comment","named":true}]},"inner":{"multiple":false,"required":false,"types":[{"type":"inner_doc_comment_marker","named":true}]},"outer":{"multiple":false,"required":false,"types":[{"type":"outer_doc_comment_marker","named":true}]}}},"boolean_literal":{"type":"boolean_literal","named":true,"fields":{}},"bounded_type":{"type":"bounded_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true},{"type":"lifetime","named":true}]}},"bracketed_type":{"type":"bracketed_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_type","named":true},{"type":"qualified_type","named":true}]}},"break_expression":{"type":"break_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_expression","named":true},{"type":"label","named":true}]}},"call_expression":{"type":"call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"arguments","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"_literal","named":true},{"type":"array_expression","named":true},{"type":"assignment_expression","named":true},{"type":"async_block","named":true},{"type":"await_expression","named":true},{"type":"binary_expression","named":true},{"type":"block","named":true},{"type":"break_expression","named":true},{"type":"call_expression","named":true},{"type":"closure_expression","named":true},{"type":"compound_assignment_expr","named":true},{"type":"const_block","named":true},{"type":"continue_expression","named":true},{"type":"field_expression","named":true},{"type":"for_expression","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"if_expression","named":true},{"type":"index_expression","named":true},{"type":"loop_expression","named":true},{"type":"macro_invocation","named":true},{"type":"match_expression","named":true},{"type":"metavariable","named":true},{"type":"parenthesized_expression","named":true},{"type":"reference_expression","named":true},{"type":"return_expression","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"struct_expression","named":true},{"type":"try_block","named":true},{"type":"try_expression","named":true},{"type":"tuple_expression","named":true},{"type":"type_cast_expression","named":true},{"type":"unary_expression","named":true},{"type":"unit_expression","named":true},{"type":"unsafe_block","named":true},{"type":"while_expression","named":true},{"type":"yield_expression","named":true}]}}},"captured_pattern":{"type":"captured_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_pattern","named":true}]}},"closure_expression":{"type":"closure_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"closure_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"_type","named":true}]}}},"closure_parameters":{"type":"closure_parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_pattern","named":true},{"type":"parameter","named":true}]}},"compound_assignment_expr":{"type":"compound_assignment_expr","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"const_block":{"type":"const_block","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}}},"const_item":{"type":"const_item","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"visibility_modifier","named":true}]}},"const_parameter":{"type":"const_parameter","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"constrained_type_parameter":{"type":"constrained_type_parameter","named":true,"fields":{"bounds":{"multiple":false,"required":true,"types":[{"type":"trait_bounds","named":true}]},"left":{"multiple":false,"required":true,"types":[{"type":"lifetime","named":true},{"type":"type_identifier","named":true}]}}},"continue_expression":{"type":"continue_expression","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"label","named":true}]}},"declaration_list":{"type":"declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_declaration_statement","named":true}]}},"dynamic_type":{"type":"dynamic_type","named":true,"fields":{"trait":{"multiple":false,"required":true,"types":[{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"higher_ranked_trait_bound","named":true},{"type":"scoped_type_identifier","named":true},{"type":"type_identifier","named":true}]}}},"else_clause":{"type":"else_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"if_expression","named":true}]}},"empty_statement":{"type":"empty_statement","named":true,"fields":{}},"enum_item":{"type":"enum_item","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"enum_variant_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"visibility_modifier","named":true},{"type":"where_clause","named":true}]}},"enum_variant":{"type":"enum_variant","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"field_declaration_list","named":true},{"type":"ordered_field_declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"visibility_modifier","named":true}]}},"enum_variant_list":{"type":"enum_variant_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_item","named":true},{"type":"enum_variant","named":true}]}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"extern_crate_declaration":{"type":"extern_crate_declaration","named":true,"fields":{"alias":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"crate","named":true},{"type":"visibility_modifier","named":true}]}},"extern_modifier":{"type":"extern_modifier","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"string_literal","named":true}]}},"field_declaration":{"type":"field_declaration","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"visibility_modifier","named":true}]}},"field_declaration_list":{"type":"field_declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_item","named":true},{"type":"field_declaration","named":true}]}},"field_expression":{"type":"field_expression","named":true,"fields":{"field":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true},{"type":"integer_literal","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"field_initializer":{"type":"field_initializer","named":true,"fields":{"field":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true},{"type":"integer_literal","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_item","named":true}]}},"field_initializer_list":{"type":"field_initializer_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"base_field_initializer","named":true},{"type":"field_initializer","named":true},{"type":"shorthand_field_initializer","named":true}]}},"field_pattern":{"type":"field_pattern","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true},{"type":"shorthand_field_identifier","named":true}]},"pattern":{"multiple":false,"required":false,"types":[{"type":"_pattern","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"mutable_specifier","named":true}]}},"for_expression":{"type":"for_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"label","named":true}]}},"for_lifetimes":{"type":"for_lifetimes","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"lifetime","named":true}]}},"foreign_mod_item":{"type":"foreign_mod_item","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"declaration_list","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"extern_modifier","named":true},{"type":"visibility_modifier","named":true}]}},"fragment_specifier":{"type":"fragment_specifier","named":true,"fields":{}},"function_item":{"type":"function_item","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"metavariable","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"_type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"function_modifiers","named":true},{"type":"visibility_modifier","named":true},{"type":"where_clause","named":true}]}},"function_modifiers":{"type":"function_modifiers","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"extern_modifier","named":true}]}},"function_signature_item":{"type":"function_signature_item","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"metavariable","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"_type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"function_modifiers","named":true},{"type":"visibility_modifier","named":true},{"type":"where_clause","named":true}]}},"function_type":{"type":"function_type","named":true,"fields":{"parameters":{"multiple":false,"required":true,"types":[{"type":"parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"_type","named":true}]},"trait":{"multiple":false,"required":false,"types":[{"type":"scoped_type_identifier","named":true},{"type":"type_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"for_lifetimes","named":true},{"type":"function_modifiers","named":true}]}},"generic_function":{"type":"generic_function","named":true,"fields":{"function":{"multiple":false,"required":true,"types":[{"type":"field_expression","named":true},{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]},"type_arguments":{"multiple":false,"required":true,"types":[{"type":"type_arguments","named":true}]}}},"generic_type":{"type":"generic_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true},{"type":"scoped_type_identifier","named":true},{"type":"type_identifier","named":true}]},"type_arguments":{"multiple":false,"required":true,"types":[{"type":"type_arguments","named":true}]}}},"generic_type_with_turbofish":{"type":"generic_type_with_turbofish","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"scoped_identifier","named":true},{"type":"type_identifier","named":true}]},"type_arguments":{"multiple":false,"required":true,"types":[{"type":"type_arguments","named":true}]}}},"higher_ranked_trait_bound":{"type":"higher_ranked_trait_bound","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"type_parameters":{"multiple":false,"required":true,"types":[{"type":"type_parameters","named":true}]}}},"if_expression":{"type":"if_expression","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else_clause","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true},{"type":"let_chain","named":true},{"type":"let_condition","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}}},"impl_item":{"type":"impl_item","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"declaration_list","named":true}]},"trait":{"multiple":false,"required":false,"types":[{"type":"generic_type","named":true},{"type":"scoped_type_identifier","named":true},{"type":"type_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"where_clause","named":true}]}},"index_expression":{"type":"index_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_expression","named":true}]}},"inner_attribute_item":{"type":"inner_attribute_item","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"attribute","named":true}]}},"inner_doc_comment_marker":{"type":"inner_doc_comment_marker","named":true,"fields":{}},"label":{"type":"label","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"let_chain":{"type":"let_chain","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_expression","named":true},{"type":"let_condition","named":true}]}},"let_condition":{"type":"let_condition","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"let_declaration":{"type":"let_declaration","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"block","named":true}]},"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"_type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"mutable_specifier","named":true}]}},"lifetime":{"type":"lifetime","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"line_comment":{"type":"line_comment","named":true,"fields":{"doc":{"multiple":false,"required":false,"types":[{"type":"doc_comment","named":true}]},"inner":{"multiple":false,"required":false,"types":[{"type":"inner_doc_comment_marker","named":true}]},"outer":{"multiple":false,"required":false,"types":[{"type":"outer_doc_comment_marker","named":true}]}}},"loop_expression":{"type":"loop_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"label","named":true}]}},"macro_definition":{"type":"macro_definition","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"macro_rule","named":true}]}},"macro_invocation":{"type":"macro_invocation","named":true,"fields":{"macro":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"token_tree","named":true}]}},"macro_rule":{"type":"macro_rule","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"token_tree_pattern","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"token_tree","named":true}]}}},"match_arm":{"type":"match_arm","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"match_pattern","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_item","named":true},{"type":"inner_attribute_item","named":true}]}},"match_block":{"type":"match_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"match_arm","named":true}]}},"match_expression":{"type":"match_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"match_block","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"match_pattern":{"type":"match_pattern","named":true,"fields":{"condition":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true},{"type":"let_chain","named":true},{"type":"let_condition","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]}},"mod_item":{"type":"mod_item","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"visibility_modifier","named":true}]}},"mut_pattern":{"type":"mut_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_pattern","named":true},{"type":"mutable_specifier","named":true}]}},"negative_literal":{"type":"negative_literal","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"float_literal","named":true},{"type":"integer_literal","named":true}]}},"never_type":{"type":"never_type","named":true,"fields":{}},"optional_type_parameter":{"type":"optional_type_parameter","named":true,"fields":{"default_type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"constrained_type_parameter","named":true},{"type":"type_identifier","named":true}]}}},"or_pattern":{"type":"or_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_pattern","named":true}]}},"ordered_field_declaration_list":{"type":"ordered_field_declaration_list","named":true,"fields":{"type":{"multiple":true,"required":false,"types":[{"type":"_type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_item","named":true},{"type":"visibility_modifier","named":true}]}},"outer_doc_comment_marker":{"type":"outer_doc_comment_marker","named":true,"fields":{}},"parameter":{"type":"parameter","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true},{"type":"self","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"mutable_specifier","named":true}]}},"parameters":{"type":"parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_type","named":true},{"type":"attribute_item","named":true},{"type":"parameter","named":true},{"type":"self_parameter","named":true},{"type":"variadic_parameter","named":true}]}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"pointer_type":{"type":"pointer_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"mutable_specifier","named":true}]}},"qualified_type":{"type":"qualified_type","named":true,"fields":{"alias":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}}},"range_expression":{"type":"range_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_expression","named":true}]}},"range_pattern":{"type":"range_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_literal_pattern","named":true},{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"super","named":true}]}},"raw_string_literal":{"type":"raw_string_literal","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"string_content","named":true}]}},"ref_pattern":{"type":"ref_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]}},"reference_expression":{"type":"reference_expression","named":true,"fields":{"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"mutable_specifier","named":true}]}},"reference_pattern":{"type":"reference_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_pattern","named":true},{"type":"mutable_specifier","named":true}]}},"reference_type":{"type":"reference_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"lifetime","named":true},{"type":"mutable_specifier","named":true}]}},"remaining_field_pattern":{"type":"remaining_field_pattern","named":true,"fields":{}},"removed_trait_bound":{"type":"removed_trait_bound","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"return_expression":{"type":"return_expression","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}},"scoped_identifier":{"type":"scoped_identifier","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"super","named":true}]},"path":{"multiple":false,"required":false,"types":[{"type":"bracketed_type","named":true},{"type":"crate","named":true},{"type":"generic_type","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"super","named":true}]}}},"scoped_type_identifier":{"type":"scoped_type_identifier","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"path":{"multiple":false,"required":false,"types":[{"type":"bracketed_type","named":true},{"type":"crate","named":true},{"type":"generic_type","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"super","named":true}]}}},"scoped_use_list":{"type":"scoped_use_list","named":true,"fields":{"list":{"multiple":false,"required":true,"types":[{"type":"use_list","named":true}]},"path":{"multiple":false,"required":false,"types":[{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"super","named":true}]}}},"self_parameter":{"type":"self_parameter","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"lifetime","named":true},{"type":"mutable_specifier","named":true},{"type":"self","named":true}]}},"shorthand_field_initializer":{"type":"shorthand_field_initializer","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute_item","named":true},{"type":"identifier","named":true}]}},"slice_pattern":{"type":"slice_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_pattern","named":true}]}},"source_file":{"type":"source_file","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_declaration_statement","named":true},{"type":"expression_statement","named":true},{"type":"shebang","named":true}]}},"static_item":{"type":"static_item","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"mutable_specifier","named":true},{"type":"visibility_modifier","named":true}]}},"string_literal":{"type":"string_literal","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"string_content","named":true}]}},"struct_expression":{"type":"struct_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"field_initializer_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"generic_type_with_turbofish","named":true},{"type":"scoped_type_identifier","named":true},{"type":"type_identifier","named":true}]}}},"struct_item":{"type":"struct_item","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"field_declaration_list","named":true},{"type":"ordered_field_declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"visibility_modifier","named":true},{"type":"where_clause","named":true}]}},"struct_pattern":{"type":"struct_pattern","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"scoped_type_identifier","named":true},{"type":"type_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"field_pattern","named":true},{"type":"remaining_field_pattern","named":true}]}},"token_binding_pattern":{"type":"token_binding_pattern","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"metavariable","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"fragment_specifier","named":true}]}}},"token_repetition":{"type":"token_repetition","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_literal","named":true},{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"mutable_specifier","named":true},{"type":"primitive_type","named":true},{"type":"self","named":true},{"type":"super","named":true},{"type":"token_repetition","named":true},{"type":"token_tree","named":true}]}},"token_repetition_pattern":{"type":"token_repetition_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_literal","named":true},{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"mutable_specifier","named":true},{"type":"primitive_type","named":true},{"type":"self","named":true},{"type":"super","named":true},{"type":"token_binding_pattern","named":true},{"type":"token_repetition_pattern","named":true},{"type":"token_tree_pattern","named":true}]}},"token_tree":{"type":"token_tree","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_literal","named":true},{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"mutable_specifier","named":true},{"type":"primitive_type","named":true},{"type":"self","named":true},{"type":"super","named":true},{"type":"token_repetition","named":true},{"type":"token_tree","named":true}]}},"token_tree_pattern":{"type":"token_tree_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_literal","named":true},{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"mutable_specifier","named":true},{"type":"primitive_type","named":true},{"type":"self","named":true},{"type":"super","named":true},{"type":"token_binding_pattern","named":true},{"type":"token_repetition_pattern","named":true},{"type":"token_tree_pattern","named":true}]}},"trait_bounds":{"type":"trait_bounds","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true},{"type":"higher_ranked_trait_bound","named":true},{"type":"lifetime","named":true}]}},"trait_item":{"type":"trait_item","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]},"bounds":{"multiple":false,"required":false,"types":[{"type":"trait_bounds","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"visibility_modifier","named":true},{"type":"where_clause","named":true}]}},"try_block":{"type":"try_block","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"try_expression":{"type":"try_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"tuple_expression":{"type":"tuple_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_expression","named":true},{"type":"attribute_item","named":true}]}},"tuple_pattern":{"type":"tuple_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_pattern","named":true},{"type":"closure_expression","named":true}]}},"tuple_struct_pattern":{"type":"tuple_struct_pattern","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"generic_type","named":true},{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"_pattern","named":true}]}},"tuple_type":{"type":"tuple_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true}]}},"type_arguments":{"type":"type_arguments","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_literal","named":true},{"type":"_type","named":true},{"type":"block","named":true},{"type":"lifetime","named":true},{"type":"trait_bounds","named":true},{"type":"type_binding","named":true}]}},"type_binding":{"type":"type_binding","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"type_arguments":{"multiple":false,"required":false,"types":[{"type":"type_arguments","named":true}]}}},"type_cast_expression":{"type":"type_cast_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"type_item":{"type":"type_item","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"visibility_modifier","named":true},{"type":"where_clause","named":true}]}},"type_parameters":{"type":"type_parameters","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute_item","named":true},{"type":"const_parameter","named":true},{"type":"constrained_type_parameter","named":true},{"type":"lifetime","named":true},{"type":"metavariable","named":true},{"type":"optional_type_parameter","named":true},{"type":"type_identifier","named":true}]}},"unary_expression":{"type":"unary_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"union_item":{"type":"union_item","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"field_declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"visibility_modifier","named":true},{"type":"where_clause","named":true}]}},"unit_expression":{"type":"unit_expression","named":true,"fields":{}},"unit_type":{"type":"unit_type","named":true,"fields":{}},"unsafe_block":{"type":"unsafe_block","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"use_as_clause":{"type":"use_as_clause","named":true,"fields":{"alias":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"path":{"multiple":false,"required":true,"types":[{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"super","named":true}]}}},"use_declaration":{"type":"use_declaration","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"scoped_use_list","named":true},{"type":"self","named":true},{"type":"super","named":true},{"type":"use_as_clause","named":true},{"type":"use_list","named":true},{"type":"use_wildcard","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"visibility_modifier","named":true}]}},"use_list":{"type":"use_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"scoped_use_list","named":true},{"type":"self","named":true},{"type":"super","named":true},{"type":"use_as_clause","named":true},{"type":"use_list","named":true},{"type":"use_wildcard","named":true}]}},"use_wildcard":{"type":"use_wildcard","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"super","named":true}]}},"variadic_parameter":{"type":"variadic_parameter","named":true,"fields":{"pattern":{"multiple":false,"required":false,"types":[{"type":"_pattern","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"mutable_specifier","named":true}]}},"visibility_modifier":{"type":"visibility_modifier","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"crate","named":true},{"type":"identifier","named":true},{"type":"metavariable","named":true},{"type":"scoped_identifier","named":true},{"type":"self","named":true},{"type":"super","named":true}]}},"where_clause":{"type":"where_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"where_predicate","named":true}]}},"where_predicate":{"type":"where_predicate","named":true,"fields":{"bounds":{"multiple":false,"required":true,"types":[{"type":"trait_bounds","named":true}]},"left":{"multiple":false,"required":true,"types":[{"type":"array_type","named":true},{"type":"generic_type","named":true},{"type":"higher_ranked_trait_bound","named":true},{"type":"lifetime","named":true},{"type":"pointer_type","named":true},{"type":"primitive_type","named":true},{"type":"reference_type","named":true},{"type":"scoped_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true}]}}},"while_expression":{"type":"while_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true},{"type":"let_chain","named":true},{"type":"let_condition","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"label","named":true}]}},"yield_expression":{"type":"yield_expression","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"_expression","named":true}]}},"char_literal":{"type":"char_literal","named":true},"crate":{"type":"crate","named":true},"doc_comment":{"type":"doc_comment","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"field_identifier":{"type":"field_identifier","named":true},"float_literal":{"type":"float_literal","named":true},"identifier":{"type":"identifier","named":true},"integer_literal":{"type":"integer_literal","named":true},"metavariable":{"type":"metavariable","named":true},"mutable_specifier":{"type":"mutable_specifier","named":true},"primitive_type":{"type":"primitive_type","named":true},"self":{"type":"self","named":true},"shebang":{"type":"shebang","named":true},"shorthand_field_identifier":{"type":"shorthand_field_identifier","named":true},"string_content":{"type":"string_content","named":true},"super":{"type":"super","named":true},"type_identifier":{"type":"type_identifier","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = rustTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "boolean_literal"
  | "empty_statement"
  | "fragment_specifier"
  | "inner_doc_comment_marker"
  | "never_type"
  | "outer_doc_comment_marker"
  | "remaining_field_pattern"
  | "unit_expression"
  | "unit_type"
  | "char_literal"
  | "crate"
  | "doc_comment"
  | "escape_sequence"
  | "field_identifier"
  | "float_literal"
  | "identifier"
  | "integer_literal"
  | "metavariable"
  | "mutable_specifier"
  | "primitive_type"
  | "self"
  | "shebang"
  | "shorthand_field_identifier"
  | "string_content"
  | "super"
  | "type_identifier"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `_declaration_statement`: `associated_type`, `attribute_item`, `const_item`, `empty_statement`, `enum_item`, `extern_crate_declaration`, … */
  export type DeclarationStatement =
    | "associated_type"
    | "attribute_item"
    | "const_item"
    | "empty_statement"
    | "enum_item"
    | "extern_crate_declaration"
    | "foreign_mod_item"
    | "function_item"
    | "function_signature_item"
    | "impl_item"
    | "inner_attribute_item"
    | "let_declaration"
    | "macro_definition"
    | "macro_invocation"
    | "mod_item"
    | "static_item"
    | "struct_item"
    | "trait_item"
    | "type_item"
    | "union_item"
    | "use_declaration";
  /** `_expression`: `boolean_literal`, `char_literal`, `float_literal`, `integer_literal`, `raw_string_literal`, `string_literal`, … */
  export type Expression =
    | Kind.Literal
    | "array_expression"
    | "assignment_expression"
    | "async_block"
    | "await_expression"
    | "binary_expression"
    | "block"
    | "break_expression"
    | "call_expression"
    | "closure_expression"
    | "compound_assignment_expr"
    | "const_block"
    | "continue_expression"
    | "field_expression"
    | "for_expression"
    | "gen_block"
    | "generic_function"
    | "identifier"
    | "if_expression"
    | "index_expression"
    | "loop_expression"
    | "macro_invocation"
    | "match_expression"
    | "metavariable"
    | "parenthesized_expression"
    | "range_expression"
    | "reference_expression"
    | "return_expression"
    | "scoped_identifier"
    | "self"
    | "struct_expression"
    | "try_block"
    | "try_expression"
    | "tuple_expression"
    | "type_cast_expression"
    | "unary_expression"
    | "unit_expression"
    | "unsafe_block"
    | "while_expression"
    | "yield_expression";
  /** `_literal`: `boolean_literal`, `char_literal`, `float_literal`, `integer_literal`, `raw_string_literal`, `string_literal` */
  export type Literal =
    | "boolean_literal"
    | "char_literal"
    | "float_literal"
    | "integer_literal"
    | "raw_string_literal"
    | "string_literal";
  /** `_literal_pattern`: `boolean_literal`, `char_literal`, `float_literal`, `integer_literal`, `negative_literal`, `raw_string_literal`, … */
  export type LiteralPattern =
    | "boolean_literal"
    | "char_literal"
    | "float_literal"
    | "integer_literal"
    | "negative_literal"
    | "raw_string_literal"
    | "string_literal";
  /** `_pattern`: `boolean_literal`, `char_literal`, `float_literal`, `integer_literal`, `negative_literal`, `raw_string_literal`, … */
  export type Pattern =
    | Kind.LiteralPattern
    | "captured_pattern"
    | "const_block"
    | "generic_pattern"
    | "identifier"
    | "macro_invocation"
    | "mut_pattern"
    | "or_pattern"
    | "range_pattern"
    | "ref_pattern"
    | "reference_pattern"
    | "remaining_field_pattern"
    | "scoped_identifier"
    | "slice_pattern"
    | "struct_pattern"
    | "tuple_pattern"
    | "tuple_struct_pattern";
  /** `_type`: `abstract_type`, `array_type`, `bounded_type`, `dynamic_type`, `function_type`, `generic_type`, … */
  export type Type =
    | "abstract_type"
    | "array_type"
    | "bounded_type"
    | "dynamic_type"
    | "function_type"
    | "generic_type"
    | "macro_invocation"
    | "metavariable"
    | "never_type"
    | "pointer_type"
    | "primitive_type"
    | "reference_type"
    | "removed_trait_bound"
    | "scoped_type_identifier"
    | "tuple_type"
    | "type_identifier"
    | "unit_type";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.abstractType()`: a `abstract_type`.
   *
   * ```text
   * impl [for type_parameters] ‹trait›
   * ```
   */
  export interface AbstractType {
    /** One of `bounded_type`, `function_type`, `generic_type`, `removed_trait_bound`, `scoped_type_identifier`, `tuple_type`, … */
    trait:
      | Child<
          | "bounded_type"
          | "function_type"
          | "generic_type"
          | "removed_trait_bound"
          | "scoped_type_identifier"
          | "tuple_type"
          | "type_identifier"
        >
      | Leaf
      | string;
    /** The children, in order. Each is `type_parameters` */
    children?: Child<"type_parameters">[];
  }
  /**
   * The input of `b.arguments()`: a `arguments`.
   *
   * ```text
   * ( [[attribute_item…] [, [attribute_item…]…]] [,] )
   * ```
   */
  export interface Arguments {
    /** The children, in order. Each is one of `_expression`, `attribute_item` */
    children?: (Child<Kind.Expression | "attribute_item"> | Leaf | string)[];
  }
  /**
   * The input of `b.arrayExpression()`: a `array_expression`.
   *
   * ```text
   * [ [attribute_item…] (; ‹length› | [[attribute_item…] [, [attribute_item…]…]] [,]) ]
   * ```
   */
  export interface ArrayExpression {
    /** `_expression` */
    length?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `_expression`, `attribute_item` */
    children?: (Child<Kind.Expression | "attribute_item"> | Leaf | string)[];
  }
  /**
   * The input of `b.arrayType()`: a `array_type`.
   *
   * ```text
   * [ ‹element› [; ‹length›] ]
   * ```
   */
  export interface ArrayType {
    /** `_type` */
    element: Child<Kind.Type> | Leaf | string;
    /** `_expression` */
    length?: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.assignmentExpression()`: a `assignment_expression`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   */
  export interface AssignmentExpression {
    /** `_expression` */
    left: Child<Kind.Expression> | Leaf | string;
    /** `_expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.associatedType()`: a `associated_type`.
   *
   * ```text
   * type ‹name› [‹typeParameters›] [‹bounds›] [where_clause] ;
   * ```
   */
  export interface AssociatedType {
    /** `trait_bounds` */
    bounds?: Child<"trait_bounds">;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `where_clause` */
    children?: Child<"where_clause">[];
  }
  /**
   * The input of `b.asyncBlock()`: a `async_block`.
   *
   * ```text
   * async [move] block
   * ```
   */
  export interface AsyncBlock {
    /** The children, in order. Each is `block` */
    children: Child<"block">[];
    /** Prints the `move` keyword. */
    move?: boolean;
  }
  /**
   * The input of `b.attribute()`: a `attribute`.
   *
   * ```text
   * (self | identifier | metavariable | super | crate | scoped_identifier) [= ‹value› | ‹arguments›]
   * ```
   */
  export interface Attribute {
    /** `token_tree` */
    arguments?: Child<"token_tree">;
    /** `_expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `crate`, `identifier`, `metavariable`, `scoped_identifier`, `self`, `super` */
    children: (
      | Child<"crate" | "identifier" | "metavariable" | "scoped_identifier" | "self" | "super">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.attributeItem()`: a `attribute_item`.
   *
   * ```text
   * # [ attribute ]
   * ```
   */
  export interface AttributeItem {
    /** The children, in order. Each is `attribute` */
    children: Child<"attribute">[];
  }
  /**
   * The input of `b.awaitExpression()`: a `await_expression`.
   *
   * ```text
   * . await
   * ```
   */
  export interface AwaitExpression {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.baseFieldInitializer()`: a `base_field_initializer`.
   *
   * ```text
   * ..
   * ```
   */
  export interface BaseFieldInitializer {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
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
    /** `!=`, `%`, `&`, `&&`, `*`, `+`, … */
    operator:
      | "!="
      | "%"
      | "&"
      | "&&"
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
   * [label :] { [expression_statement…] }
   * ```
   */
  export interface Block {
    /** The children, in order. Each is one of `_declaration_statement`, `_expression`, `expression_statement`, `label` */
    children?: (
      | Child<Kind.DeclarationStatement | Kind.Expression | "expression_statement" | "label">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.blockComment()`: a `block_comment`.
   *
   * ```text
   * /* [(‹outer› | ‹inner›) [‹doc›]] *\/
   * ```
   */
  export interface BlockComment {
    /** `doc_comment` */
    doc?: Child<"doc_comment"> | Leaf | string;
    /** `inner_doc_comment_marker` */
    inner?: Child<"inner_doc_comment_marker"> | Leaf | string;
    /** `outer_doc_comment_marker` */
    outer?: Child<"outer_doc_comment_marker"> | Leaf | string;
  }
  /**
   * The input of `b.boundedType()`: a `bounded_type`.
   *
   * ```text
   * (lifetime | use_bounds) + (lifetime | use_bounds)
   * ```
   */
  export interface BoundedType {
    /** The children, in order. Each is one of `_type`, `lifetime`, `use_bounds` */
    children: (Child<Kind.Type | "lifetime" | "use_bounds"> | Leaf | string)[];
  }
  /**
   * The input of `b.bracketedType()`: a `bracketed_type`.
   *
   * ```text
   * < qualified_type >
   * ```
   */
  export interface BracketedType {
    /** The children, in order. Each is one of `_type`, `qualified_type` */
    children: (Child<Kind.Type | "qualified_type"> | Leaf | string)[];
  }
  /**
   * The input of `b.breakExpression()`: a `break_expression`.
   *
   * ```text
   * break [label]
   * ```
   */
  export interface BreakExpression {
    /** The children, in order. Each is one of `_expression`, `label` */
    children?: (Child<Kind.Expression | "label"> | Leaf | string)[];
  }
  /**
   * The input of `b.callExpression()`: a `call_expression`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   */
  export interface CallExpression {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments">;
    /** One of `_literal`, `array_expression`, `assignment_expression`, `async_block`, `await_expression`, `binary_expression`, …. Leave it out for an empty `array_expression`. */
    function?:
      | Child<
          | Kind.Literal
          | "array_expression"
          | "assignment_expression"
          | "async_block"
          | "await_expression"
          | "binary_expression"
          | "block"
          | "break_expression"
          | "call_expression"
          | "closure_expression"
          | "compound_assignment_expr"
          | "const_block"
          | "continue_expression"
          | "field_expression"
          | "for_expression"
          | "gen_block"
          | "generic_function"
          | "identifier"
          | "if_expression"
          | "index_expression"
          | "loop_expression"
          | "macro_invocation"
          | "match_expression"
          | "metavariable"
          | "parenthesized_expression"
          | Kind.Expression
          | "reference_expression"
          | "return_expression"
          | "scoped_identifier"
          | "self"
          | "struct_expression"
          | "try_block"
          | "try_expression"
          | "tuple_expression"
          | "type_cast_expression"
          | "unary_expression"
          | "unit_expression"
          | "unsafe_block"
          | "while_expression"
          | "yield_expression"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.capturedPattern()`: a `captured_pattern`.
   *
   * ```text
   * identifier @
   * ```
   */
  export interface CapturedPattern {
    /** The children, in order. Each is `_pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.closureExpression()`: a `closure_expression`.
   *
   * ```text
   * [static] [async] [move] ‹parameters› ([-> ‹returnType›] ‹body› | ‹body›)
   * ```
   */
  export interface ClosureExpression {
    /** `_expression`, or `_` */
    body: Child<Kind.Expression> | Leaf | string | "_";
    /** `closure_parameters` */
    parameters: Child<"closure_parameters">;
    /** `_type` */
    returnType?: Child<Kind.Type> | Leaf | string;
    /** Prints the `async` keyword. */
    async?: boolean;
    /** Prints the `move` keyword. */
    move?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
  }
  /**
   * The input of `b.closureParameters()`: a `closure_parameters`.
   *
   * ```text
   * | [parameter [, parameter…]] |
   * ```
   */
  export interface ClosureParameters {
    /** The children, in order. Each is one of `_pattern`, `parameter` */
    children?: (Child<Kind.Pattern | "parameter"> | Leaf | string)[];
  }
  /**
   * The input of `b.compoundAssignmentExpr()`: a `compound_assignment_expr`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface CompoundAssignmentExpr {
    /** `_expression` */
    left: Child<Kind.Expression> | Leaf | string;
    /** `%=`, `&=`, `*=`, `+=`, `-=`, `/=`, … */
    operator: "%=" | "&=" | "*=" | "+=" | "-=" | "/=" | "<<=" | ">>=" | "^=" | "|=";
    /** `_expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.constBlock()`: a `const_block`.
   *
   * ```text
   * const ‹body›
   * ```
   */
  export interface ConstBlock {
    /** `block` */
    body: Child<"block">;
  }
  /**
   * The input of `b.constItem()`: a `const_item`.
   *
   * ```text
   * [visibility_modifier] const ‹name› : ‹type› [= ‹value›] ;
   * ```
   */
  export interface ConstItem {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `_expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `visibility_modifier` */
    children?: Child<"visibility_modifier">[];
  }
  /**
   * The input of `b.constParameter()`: a `const_parameter`.
   *
   * ```text
   * const ‹name› : ‹type› [= ‹value›]
   * ```
   */
  export interface ConstParameter {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** One of `_literal`, `block`, `identifier`, `negative_literal` */
    value?: Child<Kind.Literal | "block" | "identifier" | "negative_literal"> | Leaf | string;
  }
  /**
   * The input of `b.continueExpression()`: a `continue_expression`.
   *
   * ```text
   * continue [label]
   * ```
   */
  export interface ContinueExpression {
    /** The children, in order. Each is `label` */
    children?: Child<"label">[];
  }
  /**
   * The input of `b.declarationList()`: a `declaration_list`.
   *
   * ```text
   * { }
   * ```
   */
  export interface DeclarationList {
    /** The children, in order. Each is `_declaration_statement` */
    children?: (Child<Kind.DeclarationStatement> | Leaf | string)[];
  }
  /**
   * The input of `b.dynamicType()`: a `dynamic_type`.
   *
   * ```text
   * dyn ‹trait›
   * ```
   */
  export interface DynamicType {
    /** One of `function_type`, `generic_type`, `higher_ranked_trait_bound`, `scoped_type_identifier`, `tuple_type`, `type_identifier` */
    trait:
      | Child<
          | "function_type"
          | "generic_type"
          | "higher_ranked_trait_bound"
          | "scoped_type_identifier"
          | "tuple_type"
          | "type_identifier"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.elseClause()`: a `else_clause`.
   *
   * ```text
   * else (block | if_expression)
   * ```
   */
  export interface ElseClause {
    /** The children, in order. Each is one of `block`, `if_expression` */
    children: Child<"block" | "if_expression">[];
  }
  /**
   * The input of `b.enumItem()`: a `enum_item`.
   *
   * ```text
   * [visibility_modifier] enum ‹name› [‹typeParameters›] [where_clause] ‹body›
   * ```
   */
  export interface EnumItem {
    /** `enum_variant_list`. Leave it out for an empty `enum_variant_list`. */
    body?: Child<"enum_variant_list">;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `visibility_modifier`, `where_clause` */
    children?: Child<"visibility_modifier" | "where_clause">[];
  }
  /**
   * The input of `b.enumVariant()`: a `enum_variant`.
   *
   * ```text
   * [visibility_modifier] ‹name› [‹body›] [= ‹value›]
   * ```
   */
  export interface EnumVariant {
    /** One of `field_declaration_list`, `ordered_field_declaration_list`. Leave it out for an empty `field_declaration_list`. */
    body?: Child<"field_declaration_list" | "ordered_field_declaration_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `_expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `visibility_modifier` */
    children?: Child<"visibility_modifier">[];
  }
  /**
   * The input of `b.enumVariantList()`: a `enum_variant_list`.
   *
   * ```text
   * { [[attribute_item…] enum_variant [, [attribute_item…] enum_variant…]] [,] }
   * ```
   */
  export interface EnumVariantList {
    /** The children, in order. Each is one of `attribute_item`, `enum_variant` */
    children?: Child<"attribute_item" | "enum_variant">[];
  }
  /**
   * The input of `b.expressionStatement()`: a `expression_statement`.
   *
   * ```text
   * (; | (unsafe_block | async_block | gen_block | try_block | block | if_expression | match_expression | while_expression | loop_expression | …
   * ```
   */
  export interface ExpressionStatement {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.externCrateDeclaration()`: a `extern_crate_declaration`.
   *
   * ```text
   * [visibility_modifier] extern crate ‹name› [as ‹alias›] ;
   * ```
   */
  export interface ExternCrateDeclaration {
    /** `identifier` */
    alias?: Child<"identifier"> | Leaf | string;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `crate`, `visibility_modifier` */
    children: (Child<"crate" | "visibility_modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.externModifier()`: a `extern_modifier`.
   *
   * ```text
   * extern [string_literal]
   * ```
   */
  export interface ExternModifier {
    /** The children, in order. Each is `string_literal` */
    children?: Child<"string_literal">[];
  }
  /**
   * The input of `b.fieldDeclaration()`: a `field_declaration`.
   *
   * ```text
   * [visibility_modifier] ‹name› : ‹type›
   * ```
   */
  export interface FieldDeclaration {
    /** `field_identifier` */
    name: Child<"field_identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is `visibility_modifier` */
    children?: Child<"visibility_modifier">[];
  }
  /**
   * The input of `b.fieldDeclarationList()`: a `field_declaration_list`.
   *
   * ```text
   * { [[attribute_item…] field_declaration [, [attribute_item…] field_declaration…]] [,] }
   * ```
   */
  export interface FieldDeclarationList {
    /** The children, in order. Each is one of `attribute_item`, `field_declaration` */
    children?: Child<"attribute_item" | "field_declaration">[];
  }
  /**
   * The input of `b.fieldExpression()`: a `field_expression`.
   *
   * ```text
   * ‹value› . ‹field›
   * ```
   */
  export interface FieldExpression {
    /** One of `field_identifier`, `integer_literal` */
    field: Child<"field_identifier" | "integer_literal"> | Leaf | string;
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.fieldInitializer()`: a `field_initializer`.
   *
   * ```text
   * [attribute_item…] ‹field› : ‹value›
   * ```
   */
  export interface FieldInitializer {
    /** One of `field_identifier`, `integer_literal` */
    field: Child<"field_identifier" | "integer_literal"> | Leaf | string;
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `attribute_item` */
    children?: Child<"attribute_item">[];
  }
  /**
   * The input of `b.fieldInitializerList()`: a `field_initializer_list`.
   *
   * ```text
   * { [(shorthand_field_initializer | field_initializer | base_field_initializer) [, (shorthand_field_initializer | field_initializer | base_fi…
   * ```
   */
  export interface FieldInitializerList {
    /** The children, in order. Each is one of `base_field_initializer`, `field_initializer`, `shorthand_field_initializer` */
    children?: Child<
      "base_field_initializer" | "field_initializer" | "shorthand_field_initializer"
    >[];
  }
  /**
   * The input of `b.fieldPattern()`: a `field_pattern`.
   *
   * ```text
   * [ref] [mutable_specifier] (‹name› | ‹name› : ‹pattern›)
   * ```
   */
  export interface FieldPattern {
    /** One of `field_identifier`, `shorthand_field_identifier` */
    name: Child<"field_identifier" | "shorthand_field_identifier"> | Leaf | string;
    /** `_pattern` */
    pattern?: Child<Kind.Pattern> | Leaf | string;
    /** The children, in order. Each is `mutable_specifier` */
    children?: (Child<"mutable_specifier"> | Leaf | string)[];
    /** Prints the `ref` keyword. */
    ref?: boolean;
  }
  /**
   * The input of `b.forExpression()`: a `for_expression`.
   *
   * ```text
   * [label :] for ‹pattern› in ‹value› ‹body›
   * ```
   */
  export interface ForExpression {
    /** `block` */
    body: Child<"block">;
    /** `_pattern` */
    pattern: Child<Kind.Pattern> | Leaf | string;
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `label` */
    children?: Child<"label">[];
  }
  /**
   * The input of `b.forLifetimes()`: a `for_lifetimes`.
   *
   * ```text
   * for < lifetime [, lifetime…] [,] >
   * ```
   */
  export interface ForLifetimes {
    /** The children, in order. Each is `lifetime` */
    children: Child<"lifetime">[];
  }
  /**
   * The input of `b.foreignModItem()`: a `foreign_mod_item`.
   *
   * ```text
   * [visibility_modifier] extern_modifier (; | ‹body›)
   * ```
   */
  export interface ForeignModItem {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** The children, in order. Each is one of `extern_modifier`, `visibility_modifier` */
    children: Child<"extern_modifier" | "visibility_modifier">[];
  }
  /**
   * The input of `b.functionItem()`: a `function_item`.
   *
   * ```text
   * [visibility_modifier] [function_modifiers] fn ‹name› [‹typeParameters›] ‹parameters› [-> ‹returnType›] [where_clause] ‹body›
   * ```
   */
  export interface FunctionItem {
    /** `block` */
    body: Child<"block">;
    /** One of `identifier`, `metavariable` */
    name: Child<"identifier" | "metavariable"> | Leaf | string;
    /** `parameters`. Leave it out for an empty `parameters`. */
    parameters?: Child<"parameters">;
    /** `_type` */
    returnType?: Child<Kind.Type> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `function_modifiers`, `visibility_modifier`, `where_clause` */
    children?: Child<"function_modifiers" | "visibility_modifier" | "where_clause">[];
  }
  /**
   * The input of `b.functionModifiers()`: a `function_modifiers`.
   *
   * ```text
   * (async | default | const | unsafe | extern_modifier)…
   * ```
   */
  export interface FunctionModifiers {
    /** The children, in order. Each is `extern_modifier` */
    children?: Child<"extern_modifier">[];
    /** Prints the `async` keyword. */
    async?: boolean;
    /** Prints the `const` keyword. */
    const?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
    /** Prints the `unsafe` keyword. */
    unsafe?: boolean;
  }
  /**
   * The input of `b.functionSignatureItem()`: a `function_signature_item`.
   *
   * ```text
   * [visibility_modifier] [function_modifiers] fn ‹name› [‹typeParameters›] ‹parameters› [-> ‹returnType›] [where_clause] ;
   * ```
   */
  export interface FunctionSignatureItem {
    /** One of `identifier`, `metavariable` */
    name: Child<"identifier" | "metavariable"> | Leaf | string;
    /** `parameters`. Leave it out for an empty `parameters`. */
    parameters?: Child<"parameters">;
    /** `_type` */
    returnType?: Child<Kind.Type> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `function_modifiers`, `visibility_modifier`, `where_clause` */
    children?: Child<"function_modifiers" | "visibility_modifier" | "where_clause">[];
  }
  /**
   * The input of `b.functionType()`: a `function_type`.
   *
   * ```text
   * [for_lifetimes] (‹trait› | [function_modifiers] fn) ‹parameters› [-> ‹returnType›]
   * ```
   */
  export interface FunctionType {
    /** `parameters`. Leave it out for an empty `parameters`. */
    parameters?: Child<"parameters">;
    /** `_type` */
    returnType?: Child<Kind.Type> | Leaf | string;
    /** One of `scoped_type_identifier`, `type_identifier` */
    trait?: Child<"scoped_type_identifier" | "type_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `for_lifetimes`, `function_modifiers` */
    children?: Child<"for_lifetimes" | "function_modifiers">[];
    /** Prints the `fn` keyword. */
    fn?: boolean;
  }
  /**
   * The input of `b.genBlock()`: a `gen_block`.
   *
   * ```text
   * gen [move] block
   * ```
   */
  export interface GenBlock {
    /** The children, in order. Each is `block` */
    children: Child<"block">[];
    /** Prints the `move` keyword. */
    move?: boolean;
  }
  /**
   * The input of `b.genericFunction()`: a `generic_function`.
   *
   * ```text
   * ‹function› :: ‹typeArguments›
   * ```
   */
  export interface GenericFunction {
    /** One of `field_expression`, `identifier`, `scoped_identifier` */
    function: Child<"field_expression" | "identifier" | "scoped_identifier"> | Leaf | string;
    /** `type_arguments` */
    typeArguments: Child<"type_arguments">;
  }
  /**
   * The input of `b.genericPattern()`: a `generic_pattern`.
   *
   * ```text
   * (identifier | scoped_identifier) :: ‹typeArguments›
   * ```
   */
  export interface GenericPattern {
    /** `type_arguments` */
    typeArguments: Child<"type_arguments">;
    /** The children, in order. Each is one of `identifier`, `scoped_identifier` */
    children: (Child<"identifier" | "scoped_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.genericType()`: a `generic_type`.
   *
   * ```text
   * ‹type› ‹typeArguments›
   * ```
   */
  export interface GenericType {
    /** One of `identifier`, `scoped_identifier`, `scoped_type_identifier`, `type_identifier` */
    type:
      | Child<"identifier" | "scoped_identifier" | "scoped_type_identifier" | "type_identifier">
      | Leaf
      | string;
    /** `type_arguments` */
    typeArguments: Child<"type_arguments">;
  }
  /**
   * The input of `b.genericTypeWithTurbofish()`: a `generic_type_with_turbofish`.
   *
   * ```text
   * ‹type› :: ‹typeArguments›
   * ```
   */
  export interface GenericTypeWithTurbofish {
    /** One of `scoped_identifier`, `type_identifier` */
    type: Child<"scoped_identifier" | "type_identifier"> | Leaf | string;
    /** `type_arguments` */
    typeArguments: Child<"type_arguments">;
  }
  /**
   * The input of `b.higherRankedTraitBound()`: a `higher_ranked_trait_bound`.
   *
   * ```text
   * for ‹typeParameters› ‹type›
   * ```
   */
  export interface HigherRankedTraitBound {
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `type_parameters` */
    typeParameters: Child<"type_parameters">;
  }
  /**
   * The input of `b.ifExpression()`: a `if_expression`.
   *
   * ```text
   * if ‹condition› ‹consequence› [‹alternative›]
   * ```
   */
  export interface IfExpression {
    /** `else_clause` */
    alternative?: Child<"else_clause">;
    /** One of `_expression`, `let_chain`, `let_condition` */
    condition: Child<Kind.Expression | "let_chain" | "let_condition"> | Leaf | string;
    /** `block` */
    consequence: Child<"block">;
  }
  /**
   * The input of `b.implItem()`: a `impl_item`.
   *
   * ```text
   * [unsafe] impl [‹typeParameters›] [[!] ‹trait› for] ‹type› [where_clause] (‹body› | ;)
   * ```
   */
  export interface ImplItem {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** One of `generic_type`, `scoped_type_identifier`, `type_identifier` */
    trait?: Child<"generic_type" | "scoped_type_identifier" | "type_identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `where_clause` */
    children?: Child<"where_clause">[];
    /** Prints the `!` keyword. */
    "!"?: boolean;
    /** Prints the `unsafe` keyword. */
    unsafe?: boolean;
  }
  /**
   * The input of `b.indexExpression()`: a `index_expression`.
   *
   * ```text
   * [ ]
   * ```
   */
  export interface IndexExpression {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.innerAttributeItem()`: a `inner_attribute_item`.
   *
   * ```text
   * # ! [ attribute ]
   * ```
   */
  export interface InnerAttributeItem {
    /** The children, in order. Each is `attribute` */
    children: Child<"attribute">[];
  }
  /**
   * The input of `b.label()`: a `label`.
   *
   * ```text
   * ' identifier
   * ```
   */
  export interface Label {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.letChain()`: a `let_chain`.
   *
   * ```text
   * ((((&& let_condition | && | let_condition && | let_condition && let_condition) && let_condition | (&& let_condition | && | let_condition &&…
   * ```
   */
  export interface LetChain {
    /** The children, in order. Each is one of `_expression`, `let_condition` */
    children: (Child<Kind.Expression | "let_condition"> | Leaf | string)[];
  }
  /**
   * The input of `b.letCondition()`: a `let_condition`.
   *
   * ```text
   * let ‹pattern› = ‹value›
   * ```
   */
  export interface LetCondition {
    /** `_pattern` */
    pattern: Child<Kind.Pattern> | Leaf | string;
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.letDeclaration()`: a `let_declaration`.
   *
   * ```text
   * let [mutable_specifier] ‹pattern› [: ‹type›] [= ‹value›] [else ‹alternative›] ;
   * ```
   */
  export interface LetDeclaration {
    /** `block` */
    alternative?: Child<"block">;
    /** `_pattern` */
    pattern: Child<Kind.Pattern> | Leaf | string;
    /** `_type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** `_expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `mutable_specifier` */
    children?: (Child<"mutable_specifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.lifetime()`: a `lifetime`.
   *
   * ```text
   * ' identifier
   * ```
   */
  export interface Lifetime {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.lifetimeParameter()`: a `lifetime_parameter`.
   *
   * ```text
   * ‹name› [‹bounds›]
   * ```
   */
  export interface LifetimeParameter {
    /** `trait_bounds` */
    bounds?: Child<"trait_bounds">;
    /** `lifetime` */
    name: Child<"lifetime">;
  }
  /**
   * The input of `b.lineComment()`: a `line_comment`.
   *
   * ```text
   * // (‹text› ‹text› | (‹outer› | ‹inner›) ‹doc› | ‹text›)
   * ```
   */
  export interface LineComment {
    /** `doc_comment` */
    doc?: Child<"doc_comment"> | Leaf | string;
    /** `inner_doc_comment_marker` */
    inner?: Child<"inner_doc_comment_marker"> | Leaf | string;
    /** `outer_doc_comment_marker` */
    outer?: Child<"outer_doc_comment_marker"> | Leaf | string;
  }
  /**
   * The input of `b.loopExpression()`: a `loop_expression`.
   *
   * ```text
   * [label :] loop ‹body›
   * ```
   */
  export interface LoopExpression {
    /** `block` */
    body: Child<"block">;
    /** The children, in order. Each is `label` */
    children?: Child<"label">[];
  }
  /**
   * The input of `b.macroDefinition()`: a `macro_definition`.
   *
   * ```text
   * macro_rules! ‹name› (( [macro_rule ;…] [macro_rule] ) ; | [ [macro_rule ;…] [macro_rule] ] ; | { [macro_rule ;…] [macro_rule] })
   * ```
   */
  export interface MacroDefinition {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `macro_rule` */
    children?: Child<"macro_rule">[];
  }
  /**
   * The input of `b.macroInvocation()`: a `macro_invocation`.
   *
   * ```text
   * ‹macro› ! token_tree
   * ```
   */
  export interface MacroInvocation {
    /** One of `identifier`, `scoped_identifier` */
    macro: Child<"identifier" | "scoped_identifier"> | Leaf | string;
    /** The children, in order. Each is `token_tree` */
    children: Child<"token_tree">[];
  }
  /**
   * The input of `b.macroRule()`: a `macro_rule`.
   *
   * ```text
   * ‹left› => ‹right›
   * ```
   */
  export interface MacroRule {
    /** `token_tree_pattern` */
    left: Child<"token_tree_pattern">;
    /** `token_tree` */
    right: Child<"token_tree">;
  }
  /**
   * The input of `b.matchArm()`: a `match_arm`.
   *
   * ```text
   * [(attribute_item | inner_attribute_item)…] ‹pattern› => (‹value› , | ‹value›)
   * ```
   */
  export interface MatchArm {
    /** `match_pattern` */
    pattern: Child<"match_pattern">;
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `attribute_item`, `inner_attribute_item` */
    children?: Child<"attribute_item" | "inner_attribute_item">[];
  }
  /**
   * The input of `b.matchBlock()`: a `match_block`.
   *
   * ```text
   * { [[match_arm…] match_arm] }
   * ```
   */
  export interface MatchBlock {
    /** The children, in order. Each is `match_arm` */
    children?: Child<"match_arm">[];
  }
  /**
   * The input of `b.matchExpression()`: a `match_expression`.
   *
   * ```text
   * match ‹value› ‹body›
   * ```
   */
  export interface MatchExpression {
    /** `match_block`. Leave it out for an empty `match_block`. */
    body?: Child<"match_block">;
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.matchPattern()`: a `match_pattern`.
   *
   * ```text
   * [if ‹condition›]
   * ```
   */
  export interface MatchPattern {
    /** One of `_expression`, `let_chain`, `let_condition` */
    condition?: Child<Kind.Expression | "let_chain" | "let_condition"> | Leaf | string;
    /** The children, in order. Each is `_pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.modItem()`: a `mod_item`.
   *
   * ```text
   * [visibility_modifier] mod ‹name› (; | ‹body›)
   * ```
   */
  export interface ModItem {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `visibility_modifier` */
    children?: Child<"visibility_modifier">[];
  }
  /**
   * The input of `b.mutPattern()`: a `mut_pattern`.
   *
   * ```text
   * mutable_specifier
   * ```
   */
  export interface MutPattern {
    /** The children, in order. Each is one of `_pattern`, `mutable_specifier` */
    children: (Child<Kind.Pattern | "mutable_specifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.negativeLiteral()`: a `negative_literal`.
   *
   * ```text
   * - integer_literal
   * ```
   */
  export interface NegativeLiteral {
    /** The children, in order. Each is one of `float_literal`, `integer_literal` */
    children: (Child<"float_literal" | "integer_literal"> | Leaf | string)[];
  }
  /**
   * The input of `b.orPattern()`: a `or_pattern`.
   *
   * ```text
   * |
   * ```
   */
  export interface OrPattern {
    /** The children, in order. Each is `_pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.orderedFieldDeclarationList()`: a `ordered_field_declaration_list`.
   *
   * ```text
   * ( [[attribute_item…] [visibility_modifier] ‹type› [, [attribute_item…] [visibility_modifier] ‹type›…]] [,] )
   * ```
   */
  export interface OrderedFieldDeclarationList {
    /** `_type` */
    type?: Many<Child<Kind.Type> | Leaf | string>;
    /** The children, in order. Each is one of `attribute_item`, `visibility_modifier` */
    children?: Child<"attribute_item" | "visibility_modifier">[];
  }
  /**
   * The input of `b.parameter()`: a `parameter`.
   *
   * ```text
   * [mutable_specifier] ‹pattern› : ‹type›
   * ```
   */
  export interface Parameter {
    /** One of `_pattern`, `self` */
    pattern: Child<Kind.Pattern | "self"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is `mutable_specifier` */
    children?: (Child<"mutable_specifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.parameters()`: a `parameters`.
   *
   * ```text
   * ( [[attribute_item] (parameter | self_parameter | variadic_parameter | _) [, [attribute_item] (parameter | self_parameter | variadic_parame…
   * ```
   */
  export interface Parameters {
    /** The children, in order. Each is one of `_type`, `attribute_item`, `parameter`, `self_parameter`, `variadic_parameter` */
    children?: (
      | Child<Kind.Type | "attribute_item" | "parameter" | "self_parameter" | "variadic_parameter">
      | Leaf
      | string
    )[];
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
   * The input of `b.pointerType()`: a `pointer_type`.
   *
   * ```text
   * * (const | mutable_specifier) ‹type›
   * ```
   */
  export interface PointerType {
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is `mutable_specifier` */
    children?: (Child<"mutable_specifier"> | Leaf | string)[];
    /** Prints the `const` keyword. */
    const?: boolean;
  }
  /**
   * The input of `b.qualifiedType()`: a `qualified_type`.
   *
   * ```text
   * ‹type› as ‹alias›
   * ```
   */
  export interface QualifiedType {
    /** `_type` */
    alias: Child<Kind.Type> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.rangeExpression()`: a `range_expression`.
   *
   * ```text
   * ((.. | ... | ..=) | ..)
   * ```
   */
  export interface RangeExpression {
    /** The children, in order. Each is `_expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `...` keyword. */
    "..."?: boolean;
  }
  /**
   * The input of `b.rangePattern()`: a `range_pattern`.
   *
   * ```text
   * (‹left› ((... | ..= | ..) ‹right› | ..) | (..= | ..) ‹right›)
   * ```
   */
  export interface RangePattern {
    /** One of `_literal_pattern`, `crate`, `identifier`, `metavariable`, `scoped_identifier`, `self`, … */
    left?:
      | Child<
          | Kind.LiteralPattern
          | "crate"
          | "identifier"
          | "metavariable"
          | "scoped_identifier"
          | "self"
          | "super"
        >
      | Leaf
      | string;
    /** One of `_literal_pattern`, `crate`, `identifier`, `metavariable`, `scoped_identifier`, `self`, … */
    right?:
      | Child<
          | Kind.LiteralPattern
          | "crate"
          | "identifier"
          | "metavariable"
          | "scoped_identifier"
          | "self"
          | "super"
        >
      | Leaf
      | string;
    /** Prints the `...` keyword. */
    "..."?: boolean;
  }
  /**
   * The input of `b.rawStringLiteral()`: a `raw_string_literal`.
   *
   * ```text
   * string_content
   * ```
   */
  export interface RawStringLiteral {
    /** The children, in order. Each is `string_content` */
    children: (Child<"string_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.refPattern()`: a `ref_pattern`.
   *
   * ```text
   * ref
   * ```
   */
  export interface RefPattern {
    /** The children, in order. Each is `_pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.referenceExpression()`: a `reference_expression`.
   *
   * ```text
   * & (raw (const | mutable_specifier) | [mutable_specifier]) ‹value›
   * ```
   */
  export interface ReferenceExpression {
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `mutable_specifier` */
    children?: (Child<"mutable_specifier"> | Leaf | string)[];
    /** Prints the `const` keyword. */
    const?: boolean;
    /** Prints the `raw` keyword. */
    raw?: boolean;
  }
  /**
   * The input of `b.referencePattern()`: a `reference_pattern`.
   *
   * ```text
   * & [mutable_specifier]
   * ```
   */
  export interface ReferencePattern {
    /** The children, in order. Each is one of `_pattern`, `mutable_specifier` */
    children: (Child<Kind.Pattern | "mutable_specifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.referenceType()`: a `reference_type`.
   *
   * ```text
   * & [lifetime] [mutable_specifier] ‹type›
   * ```
   */
  export interface ReferenceType {
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `lifetime`, `mutable_specifier` */
    children?: (Child<"lifetime" | "mutable_specifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.removedTraitBound()`: a `removed_trait_bound`.
   *
   * ```text
   * ?
   * ```
   */
  export interface RemovedTraitBound {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.returnExpression()`: a `return_expression`.
   *
   * ```text
   * return
   * ```
   */
  export interface ReturnExpression {
    /** The children, in order. Each is `_expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `return` keyword. */
    return?: boolean;
  }
  /**
   * The input of `b.scopedIdentifier()`: a `scoped_identifier`.
   *
   * ```text
   * [‹path›] :: ‹name›
   * ```
   */
  export interface ScopedIdentifier {
    /** One of `identifier`, `super` */
    name: Child<"identifier" | "super"> | Leaf | string;
    /** One of `bracketed_type`, `crate`, `generic_type`, `identifier`, `metavariable`, `scoped_identifier`, … */
    path?:
      | Child<
          | "bracketed_type"
          | "crate"
          | "generic_type"
          | "identifier"
          | "metavariable"
          | "scoped_identifier"
          | "self"
          | "super"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.scopedTypeIdentifier()`: a `scoped_type_identifier`.
   *
   * ```text
   * [‹path›] :: ‹name›
   * ```
   */
  export interface ScopedTypeIdentifier {
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** One of `bracketed_type`, `crate`, `generic_type`, `identifier`, `metavariable`, `scoped_identifier`, … */
    path?:
      | Child<
          | "bracketed_type"
          | "crate"
          | "generic_type"
          | "identifier"
          | "metavariable"
          | "scoped_identifier"
          | "self"
          | "super"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.scopedUseList()`: a `scoped_use_list`.
   *
   * ```text
   * [‹path›] :: ‹list›
   * ```
   */
  export interface ScopedUseList {
    /** `use_list`. Leave it out for an empty `use_list`. */
    list?: Child<"use_list">;
    /** One of `crate`, `identifier`, `metavariable`, `scoped_identifier`, `self`, `super` */
    path?:
      | Child<"crate" | "identifier" | "metavariable" | "scoped_identifier" | "self" | "super">
      | Leaf
      | string;
  }
  /**
   * The input of `b.selfParameter()`: a `self_parameter`.
   *
   * ```text
   * [&] [lifetime] [mutable_specifier] self
   * ```
   */
  export interface SelfParameter {
    /** The children, in order. Each is one of `lifetime`, `mutable_specifier`, `self` */
    children: (Child<"lifetime" | "mutable_specifier" | "self"> | Leaf | string)[];
  }
  /**
   * The input of `b.shorthandFieldInitializer()`: a `shorthand_field_initializer`.
   *
   * ```text
   * [attribute_item…] identifier
   * ```
   */
  export interface ShorthandFieldInitializer {
    /** The children, in order. Each is one of `attribute_item`, `identifier` */
    children: (Child<"attribute_item" | "identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.slicePattern()`: a `slice_pattern`.
   *
   * ```text
   * [ [[,…]] [,] ]
   * ```
   */
  export interface SlicePattern {
    /** The children, in order. Each is `_pattern` */
    children?: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.sourceFile()`: a `source_file`.
   *
   * ```text
   * [shebang] [expression_statement…]
   * ```
   */
  export interface SourceFile {
    /** The children, in order. Each is one of `_declaration_statement`, `expression_statement`, `shebang` */
    children?: (
      | Child<Kind.DeclarationStatement | "expression_statement" | "shebang">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.staticItem()`: a `static_item`.
   *
   * ```text
   * [visibility_modifier] static [ref] [mutable_specifier] ‹name› : ‹type› [= ‹value›] ;
   * ```
   */
  export interface StaticItem {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `_expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `mutable_specifier`, `visibility_modifier` */
    children?: (Child<"mutable_specifier" | "visibility_modifier"> | Leaf | string)[];
    /** Prints the `ref` keyword. */
    ref?: boolean;
  }
  /**
   * The input of `b.stringLiteral()`: a `string_literal`.
   *
   * ```text
   * " [escape_sequence…] "
   * ```
   */
  export interface StringLiteral {
    /** The children, in order. Each is one of `escape_sequence`, `string_content` */
    children?: (Child<"escape_sequence" | "string_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.structExpression()`: a `struct_expression`.
   *
   * ```text
   * ‹name› ‹body›
   * ```
   */
  export interface StructExpression {
    /** `field_initializer_list`. Leave it out for an empty `field_initializer_list`. */
    body?: Child<"field_initializer_list">;
    /** One of `generic_type_with_turbofish`, `scoped_type_identifier`, `type_identifier` */
    name:
      | Child<"generic_type_with_turbofish" | "scoped_type_identifier" | "type_identifier">
      | Leaf
      | string;
  }
  /**
   * The input of `b.structItem()`: a `struct_item`.
   *
   * ```text
   * [visibility_modifier] struct ‹name› [‹typeParameters›] ([where_clause] ‹body› | ‹body› [where_clause] ; | ;)
   * ```
   */
  export interface StructItem {
    /** One of `field_declaration_list`, `ordered_field_declaration_list`. Leave it out for an empty `field_declaration_list`. */
    body?: Child<"field_declaration_list" | "ordered_field_declaration_list">;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `visibility_modifier`, `where_clause` */
    children?: Child<"visibility_modifier" | "where_clause">[];
  }
  /**
   * The input of `b.structPattern()`: a `struct_pattern`.
   *
   * ```text
   * ‹type› { [(field_pattern | remaining_field_pattern) [, (field_pattern | remaining_field_pattern)…]] [,] }
   * ```
   */
  export interface StructPattern {
    /** One of `scoped_type_identifier`, `type_identifier` */
    type: Child<"scoped_type_identifier" | "type_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `field_pattern`, `remaining_field_pattern` */
    children?: (Child<"field_pattern" | "remaining_field_pattern"> | Leaf | string)[];
  }
  /**
   * The input of `b.tokenBindingPattern()`: a `token_binding_pattern`.
   *
   * ```text
   * ‹name› : ‹type›
   * ```
   */
  export interface TokenBindingPattern {
    /** `metavariable` */
    name: Child<"metavariable"> | Leaf | string;
    /** `fragment_specifier` */
    type: Child<"fragment_specifier"> | Leaf | string;
  }
  /**
   * The input of `b.tokenRepetition()`: a `token_repetition`.
   *
   * ```text
   * $ ( [(token_tree | token_repetition | metavariable | (identifier | mutable_specifier | self | super | crate | primitive_type | (+ | - | * |…
   * ```
   */
  export interface TokenRepetition {
    /** The children, in order. Each is one of `_literal`, `crate`, `identifier`, `metavariable`, `mutable_specifier`, `primitive_type`, … */
    children?: (
      | Child<
          | Kind.Literal
          | "crate"
          | "identifier"
          | "metavariable"
          | "mutable_specifier"
          | "primitive_type"
          | "self"
          | "super"
          | "token_repetition"
          | "token_tree"
        >
      | Leaf
      | string
    )[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `?` keyword. */
    "?"?: boolean;
    /** Prints the `as` keyword. */
    as?: boolean;
    /** Prints the `async` keyword. */
    async?: boolean;
    /** Prints the `await` keyword. */
    await?: boolean;
    /** Prints the `break` keyword. */
    break?: boolean;
    /** Prints the `const` keyword. */
    const?: boolean;
    /** Prints the `continue` keyword. */
    continue?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
    /** Prints the `enum` keyword. */
    enum?: boolean;
    /** Prints the `fn` keyword. */
    fn?: boolean;
    /** Prints the `for` keyword. */
    for?: boolean;
    /** Prints the `gen` keyword. */
    gen?: boolean;
    /** Prints the `if` keyword. */
    if?: boolean;
    /** Prints the `impl` keyword. */
    impl?: boolean;
    /** Prints the `let` keyword. */
    let?: boolean;
    /** Prints the `loop` keyword. */
    loop?: boolean;
    /** Prints the `match` keyword. */
    match?: boolean;
    /** Prints the `mod` keyword. */
    mod?: boolean;
    /** Prints the `pub` keyword. */
    pub?: boolean;
    /** Prints the `return` keyword. */
    return?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
    /** Prints the `struct` keyword. */
    struct?: boolean;
    /** Prints the `trait` keyword. */
    trait?: boolean;
    /** Prints the `type` keyword. */
    type?: boolean;
    /** Prints the `union` keyword. */
    union?: boolean;
    /** Prints the `unsafe` keyword. */
    unsafe?: boolean;
    /** Prints the `use` keyword. */
    use?: boolean;
    /** Prints the `where` keyword. */
    where?: boolean;
    /** Prints the `while` keyword. */
    while?: boolean;
  }
  /**
   * The input of `b.tokenRepetitionPattern()`: a `token_repetition_pattern`.
   *
   * ```text
   * $ ( [(token_tree_pattern | token_repetition_pattern | token_binding_pattern | metavariable | (identifier | mutable_specifier | self | super…
   * ```
   */
  export interface TokenRepetitionPattern {
    /** The children, in order. Each is one of `_literal`, `crate`, `identifier`, `metavariable`, `mutable_specifier`, `primitive_type`, … */
    children?: (
      | Child<
          | Kind.Literal
          | "crate"
          | "identifier"
          | "metavariable"
          | "mutable_specifier"
          | "primitive_type"
          | "self"
          | "super"
          | "token_binding_pattern"
          | "token_repetition_pattern"
          | "token_tree_pattern"
        >
      | Leaf
      | string
    )[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `?` keyword. */
    "?"?: boolean;
    /** Prints the `as` keyword. */
    as?: boolean;
    /** Prints the `async` keyword. */
    async?: boolean;
    /** Prints the `await` keyword. */
    await?: boolean;
    /** Prints the `break` keyword. */
    break?: boolean;
    /** Prints the `const` keyword. */
    const?: boolean;
    /** Prints the `continue` keyword. */
    continue?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
    /** Prints the `enum` keyword. */
    enum?: boolean;
    /** Prints the `fn` keyword. */
    fn?: boolean;
    /** Prints the `for` keyword. */
    for?: boolean;
    /** Prints the `gen` keyword. */
    gen?: boolean;
    /** Prints the `if` keyword. */
    if?: boolean;
    /** Prints the `impl` keyword. */
    impl?: boolean;
    /** Prints the `let` keyword. */
    let?: boolean;
    /** Prints the `loop` keyword. */
    loop?: boolean;
    /** Prints the `match` keyword. */
    match?: boolean;
    /** Prints the `mod` keyword. */
    mod?: boolean;
    /** Prints the `pub` keyword. */
    pub?: boolean;
    /** Prints the `return` keyword. */
    return?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
    /** Prints the `struct` keyword. */
    struct?: boolean;
    /** Prints the `trait` keyword. */
    trait?: boolean;
    /** Prints the `type` keyword. */
    type?: boolean;
    /** Prints the `union` keyword. */
    union?: boolean;
    /** Prints the `unsafe` keyword. */
    unsafe?: boolean;
    /** Prints the `use` keyword. */
    use?: boolean;
    /** Prints the `where` keyword. */
    where?: boolean;
    /** Prints the `while` keyword. */
    while?: boolean;
  }
  /**
   * The input of `b.tokenTree()`: a `token_tree`.
   *
   * ```text
   * (( [(token_tree | token_repetition | metavariable | (identifier | mutable_specifier | self | super | crate | primitive_type | (+ | - | * | …
   * ```
   */
  export interface TokenTree {
    /** The children, in order. Each is one of `_literal`, `crate`, `identifier`, `metavariable`, `mutable_specifier`, `primitive_type`, … */
    children?: (
      | Child<
          | Kind.Literal
          | "crate"
          | "identifier"
          | "metavariable"
          | "mutable_specifier"
          | "primitive_type"
          | "self"
          | "super"
          | "token_repetition"
          | "token_tree"
        >
      | Leaf
      | string
    )[];
    /** Prints the `as` keyword. */
    as?: boolean;
    /** Prints the `async` keyword. */
    async?: boolean;
    /** Prints the `await` keyword. */
    await?: boolean;
    /** Prints the `break` keyword. */
    break?: boolean;
    /** Prints the `const` keyword. */
    const?: boolean;
    /** Prints the `continue` keyword. */
    continue?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
    /** Prints the `enum` keyword. */
    enum?: boolean;
    /** Prints the `fn` keyword. */
    fn?: boolean;
    /** Prints the `for` keyword. */
    for?: boolean;
    /** Prints the `gen` keyword. */
    gen?: boolean;
    /** Prints the `if` keyword. */
    if?: boolean;
    /** Prints the `impl` keyword. */
    impl?: boolean;
    /** Prints the `let` keyword. */
    let?: boolean;
    /** Prints the `loop` keyword. */
    loop?: boolean;
    /** Prints the `match` keyword. */
    match?: boolean;
    /** Prints the `mod` keyword. */
    mod?: boolean;
    /** Prints the `pub` keyword. */
    pub?: boolean;
    /** Prints the `return` keyword. */
    return?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
    /** Prints the `struct` keyword. */
    struct?: boolean;
    /** Prints the `trait` keyword. */
    trait?: boolean;
    /** Prints the `type` keyword. */
    type?: boolean;
    /** Prints the `union` keyword. */
    union?: boolean;
    /** Prints the `unsafe` keyword. */
    unsafe?: boolean;
    /** Prints the `use` keyword. */
    use?: boolean;
    /** Prints the `where` keyword. */
    where?: boolean;
    /** Prints the `while` keyword. */
    while?: boolean;
  }
  /**
   * The input of `b.tokenTreePattern()`: a `token_tree_pattern`.
   *
   * ```text
   * (( [(token_tree_pattern | token_repetition_pattern | token_binding_pattern | metavariable | (identifier | mutable_specifier | self | super …
   * ```
   */
  export interface TokenTreePattern {
    /** The children, in order. Each is one of `_literal`, `crate`, `identifier`, `metavariable`, `mutable_specifier`, `primitive_type`, … */
    children?: (
      | Child<
          | Kind.Literal
          | "crate"
          | "identifier"
          | "metavariable"
          | "mutable_specifier"
          | "primitive_type"
          | "self"
          | "super"
          | "token_binding_pattern"
          | "token_repetition_pattern"
          | "token_tree_pattern"
        >
      | Leaf
      | string
    )[];
    /** Prints the `as` keyword. */
    as?: boolean;
    /** Prints the `async` keyword. */
    async?: boolean;
    /** Prints the `await` keyword. */
    await?: boolean;
    /** Prints the `break` keyword. */
    break?: boolean;
    /** Prints the `const` keyword. */
    const?: boolean;
    /** Prints the `continue` keyword. */
    continue?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
    /** Prints the `enum` keyword. */
    enum?: boolean;
    /** Prints the `fn` keyword. */
    fn?: boolean;
    /** Prints the `for` keyword. */
    for?: boolean;
    /** Prints the `gen` keyword. */
    gen?: boolean;
    /** Prints the `if` keyword. */
    if?: boolean;
    /** Prints the `impl` keyword. */
    impl?: boolean;
    /** Prints the `let` keyword. */
    let?: boolean;
    /** Prints the `loop` keyword. */
    loop?: boolean;
    /** Prints the `match` keyword. */
    match?: boolean;
    /** Prints the `mod` keyword. */
    mod?: boolean;
    /** Prints the `pub` keyword. */
    pub?: boolean;
    /** Prints the `return` keyword. */
    return?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
    /** Prints the `struct` keyword. */
    struct?: boolean;
    /** Prints the `trait` keyword. */
    trait?: boolean;
    /** Prints the `type` keyword. */
    type?: boolean;
    /** Prints the `union` keyword. */
    union?: boolean;
    /** Prints the `unsafe` keyword. */
    unsafe?: boolean;
    /** Prints the `use` keyword. */
    use?: boolean;
    /** Prints the `where` keyword. */
    where?: boolean;
    /** Prints the `while` keyword. */
    while?: boolean;
  }
  /**
   * The input of `b.traitBounds()`: a `trait_bounds`.
   *
   * ```text
   * : (lifetime | higher_ranked_trait_bound) [+ (lifetime | higher_ranked_trait_bound)…]
   * ```
   */
  export interface TraitBounds {
    /** The children, in order. Each is one of `_type`, `higher_ranked_trait_bound`, `lifetime` */
    children: (Child<Kind.Type | "higher_ranked_trait_bound" | "lifetime"> | Leaf | string)[];
  }
  /**
   * The input of `b.traitItem()`: a `trait_item`.
   *
   * ```text
   * [visibility_modifier] [unsafe] trait ‹name› [‹typeParameters›] [‹bounds›] [where_clause] ‹body›
   * ```
   */
  export interface TraitItem {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** `trait_bounds` */
    bounds?: Child<"trait_bounds">;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `visibility_modifier`, `where_clause` */
    children?: Child<"visibility_modifier" | "where_clause">[];
    /** Prints the `unsafe` keyword. */
    unsafe?: boolean;
  }
  /**
   * The input of `b.tryBlock()`: a `try_block`.
   *
   * ```text
   * try block
   * ```
   */
  export interface TryBlock {
    /** The children, in order. Each is `block` */
    children: Child<"block">[];
  }
  /**
   * The input of `b.tryExpression()`: a `try_expression`.
   *
   * ```text
   * ?
   * ```
   */
  export interface TryExpression {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.tupleExpression()`: a `tuple_expression`.
   *
   * ```text
   * ( [attribute_item…] , [,…] )
   * ```
   */
  export interface TupleExpression {
    /** The children, in order. Each is one of `_expression`, `attribute_item` */
    children: (Child<Kind.Expression | "attribute_item"> | Leaf | string)[];
  }
  /**
   * The input of `b.tuplePattern()`: a `tuple_pattern`.
   *
   * ```text
   * ( [closure_expression [, closure_expression…]] [,] )
   * ```
   */
  export interface TuplePattern {
    /** The children, in order. Each is one of `_pattern`, `closure_expression` */
    children?: (Child<Kind.Pattern | "closure_expression"> | Leaf | string)[];
  }
  /**
   * The input of `b.tupleStructPattern()`: a `tuple_struct_pattern`.
   *
   * ```text
   * ‹type› ( [[,…]] [,] )
   * ```
   */
  export interface TupleStructPattern {
    /** One of `generic_type`, `identifier`, `scoped_identifier` */
    type: Child<"generic_type" | "identifier" | "scoped_identifier"> | Leaf | string;
    /** The children, in order. Each is `_pattern` */
    children?: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.tupleType()`: a `tuple_type`.
   *
   * ```text
   * ( [,…] [,] )
   * ```
   */
  export interface TupleType {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.typeArguments()`: a `type_arguments`.
   *
   * ```text
   * < (type_binding | lifetime | block) [trait_bounds] [, (type_binding | lifetime | block) [trait_bounds]…] [,] >
   * ```
   */
  export interface TypeArguments {
    /** The children, in order. Each is one of `_literal`, `_type`, `block`, `lifetime`, `trait_bounds`, `type_binding` */
    children: (
      | Child<Kind.Literal | Kind.Type | "block" | "lifetime" | "trait_bounds" | "type_binding">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.typeBinding()`: a `type_binding`.
   *
   * ```text
   * ‹name› [‹typeArguments›] = ‹type›
   * ```
   */
  export interface TypeBinding {
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `type_arguments` */
    typeArguments?: Child<"type_arguments">;
  }
  /**
   * The input of `b.typeCastExpression()`: a `type_cast_expression`.
   *
   * ```text
   * ‹value› as ‹type›
   * ```
   */
  export interface TypeCastExpression {
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.typeItem()`: a `type_item`.
   *
   * ```text
   * [visibility_modifier] type ‹name› [‹typeParameters›] [where_clause] = ‹type› [where_clause] ;
   * ```
   */
  export interface TypeItem {
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `_type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `visibility_modifier`, `where_clause` */
    children?: Child<"visibility_modifier" | "where_clause">[];
  }
  /**
   * The input of `b.typeParameter()`: a `type_parameter`.
   *
   * ```text
   * ‹name› [‹bounds›] [= ‹defaultType›]
   * ```
   */
  export interface TypeParameter {
    /** `trait_bounds` */
    bounds?: Child<"trait_bounds">;
    /** `_type` */
    defaultType?: Child<Kind.Type> | Leaf | string;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.typeParameters()`: a `type_parameters`.
   *
   * ```text
   * < [attribute_item…] (metavariable | type_parameter | lifetime_parameter | const_parameter) [, [attribute_item…] (metavariable | type_parame…
   * ```
   */
  export interface TypeParameters {
    /** The children, in order. Each is one of `attribute_item`, `const_parameter`, `lifetime_parameter`, `metavariable`, `type_parameter` */
    children: (
      | Child<
          | "attribute_item"
          | "const_parameter"
          | "lifetime_parameter"
          | "metavariable"
          | "type_parameter"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.unaryExpression()`: a `unary_expression`.
   *
   * ```text
   * (- | * | !)
   * ```
   */
  export interface UnaryExpression {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `!` keyword. */
    "!"?: boolean;
    /** Prints the `*` keyword. */
    "*"?: boolean;
  }
  /**
   * The input of `b.unionItem()`: a `union_item`.
   *
   * ```text
   * [visibility_modifier] union ‹name› [‹typeParameters›] [where_clause] ‹body›
   * ```
   */
  export interface UnionItem {
    /** `field_declaration_list`. Leave it out for an empty `field_declaration_list`. */
    body?: Child<"field_declaration_list">;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `visibility_modifier`, `where_clause` */
    children?: Child<"visibility_modifier" | "where_clause">[];
  }
  /**
   * The input of `b.unsafeBlock()`: a `unsafe_block`.
   *
   * ```text
   * unsafe block
   * ```
   */
  export interface UnsafeBlock {
    /** The children, in order. Each is `block` */
    children: Child<"block">[];
  }
  /**
   * The input of `b.useAsClause()`: a `use_as_clause`.
   *
   * ```text
   * ‹path› as ‹alias›
   * ```
   */
  export interface UseAsClause {
    /** `identifier` */
    alias: Child<"identifier"> | Leaf | string;
    /** One of `crate`, `identifier`, `metavariable`, `scoped_identifier`, `self`, `super` */
    path:
      | Child<"crate" | "identifier" | "metavariable" | "scoped_identifier" | "self" | "super">
      | Leaf
      | string;
  }
  /**
   * The input of `b.useBounds()`: a `use_bounds`.
   *
   * ```text
   * use < [(lifetime | type_identifier) [, (lifetime | type_identifier)…]] [,] >
   * ```
   */
  export interface UseBounds {
    /** The children, in order. Each is one of `lifetime`, `type_identifier` */
    children?: (Child<"lifetime" | "type_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.useDeclaration()`: a `use_declaration`.
   *
   * ```text
   * [visibility_modifier] use ‹argument› ;
   * ```
   */
  export interface UseDeclaration {
    /** One of `crate`, `identifier`, `metavariable`, `scoped_identifier`, `scoped_use_list`, `self`, …. Leave it out for an empty `use_list`. */
    argument?:
      | Child<
          | "crate"
          | "identifier"
          | "metavariable"
          | "scoped_identifier"
          | "scoped_use_list"
          | "self"
          | "super"
          | "use_as_clause"
          | "use_list"
          | "use_wildcard"
        >
      | Leaf
      | string;
    /** The children, in order. Each is `visibility_modifier` */
    children?: Child<"visibility_modifier">[];
  }
  /**
   * The input of `b.useList()`: a `use_list`.
   *
   * ```text
   * { [((self | identifier | metavariable | super | crate | scoped_identifier) | use_as_clause | use_list | scoped_use_list | use_wildcard) [, …
   * ```
   */
  export interface UseList {
    /** The children, in order. Each is one of `crate`, `identifier`, `metavariable`, `scoped_identifier`, `scoped_use_list`, `self`, … */
    children?: (
      | Child<
          | "crate"
          | "identifier"
          | "metavariable"
          | "scoped_identifier"
          | "scoped_use_list"
          | "self"
          | "super"
          | "use_as_clause"
          | "use_list"
          | "use_wildcard"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.useWildcard()`: a `use_wildcard`.
   *
   * ```text
   * [[self | identifier | metavariable | super | crate | scoped_identifier] ::] *
   * ```
   */
  export interface UseWildcard {
    /** The children, in order. Each is one of `crate`, `identifier`, `metavariable`, `scoped_identifier`, `self`, `super` */
    children?: (
      | Child<"crate" | "identifier" | "metavariable" | "scoped_identifier" | "self" | "super">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.variadicParameter()`: a `variadic_parameter`.
   *
   * ```text
   * [mutable_specifier] [‹pattern› :] ...
   * ```
   */
  export interface VariadicParameter {
    /** `_pattern` */
    pattern?: Child<Kind.Pattern> | Leaf | string;
    /** The children, in order. Each is `mutable_specifier` */
    children?: (Child<"mutable_specifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.visibilityModifier()`: a `visibility_modifier`.
   *
   * ```text
   * (crate | pub [ (self | super | crate | in (self | identifier | metavariable | super | crate | scoped_identifier)) ])
   * ```
   */
  export interface VisibilityModifier {
    /** The children, in order. Each is one of `crate`, `identifier`, `metavariable`, `scoped_identifier`, `self`, `super` */
    children?: (
      | Child<"crate" | "identifier" | "metavariable" | "scoped_identifier" | "self" | "super">
      | Leaf
      | string
    )[];
    /** Prints the `in` keyword. */
    in?: boolean;
    /** Prints the `pub` keyword. */
    pub?: boolean;
  }
  /**
   * The input of `b.whereClause()`: a `where_clause`.
   *
   * ```text
   * where [where_predicate [, where_predicate…] [,]]
   * ```
   */
  export interface WhereClause {
    /** The children, in order. Each is `where_predicate` */
    children?: Child<"where_predicate">[];
  }
  /**
   * The input of `b.wherePredicate()`: a `where_predicate`.
   *
   * ```text
   * ‹left› ‹bounds›
   * ```
   */
  export interface WherePredicate {
    /** `trait_bounds` */
    bounds: Child<"trait_bounds">;
    /** One of `array_type`, `generic_type`, `higher_ranked_trait_bound`, `lifetime`, `pointer_type`, `primitive_type`, … */
    left:
      | Child<
          | "array_type"
          | "generic_type"
          | "higher_ranked_trait_bound"
          | "lifetime"
          | "pointer_type"
          | "primitive_type"
          | "reference_type"
          | "scoped_type_identifier"
          | "tuple_type"
          | "type_identifier"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.whileExpression()`: a `while_expression`.
   *
   * ```text
   * [label :] while ‹condition› ‹body›
   * ```
   */
  export interface WhileExpression {
    /** `block` */
    body: Child<"block">;
    /** One of `_expression`, `let_chain`, `let_condition` */
    condition: Child<Kind.Expression | "let_chain" | "let_condition"> | Leaf | string;
    /** The children, in order. Each is `label` */
    children?: Child<"label">[];
  }
  /**
   * The input of `b.yieldExpression()`: a `yield_expression`.
   *
   * ```text
   * yield
   * ```
   */
  export interface YieldExpression {
    /** The children, in order. Each is `_expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `yield` keyword. */
    yield?: boolean;
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `abstract_type`.
   *
   * ```text
   * impl [for type_parameters] ‹trait›
   * ```
   *
   * Required: `trait`.
   * Optional: `children`.
   */
  abstractType(input: Input.AbstractType): Built<"abstract_type">;
  /**
   * Builds a `arguments`.
   *
   * ```text
   * ( [[attribute_item…] [, [attribute_item…]…]] [,] )
   * ```
   *
   * Optional: `children`.
   */
  arguments(
    input?: Input.Arguments | (Child<Kind.Expression | "attribute_item"> | Leaf | string)[],
  ): Built<"arguments">;
  /**
   * Builds a `array_expression`.
   *
   * ```text
   * [ [attribute_item…] (; ‹length› | [[attribute_item…] [, [attribute_item…]…]] [,]) ]
   * ```
   *
   * Optional: `length`, `children`.
   */
  arrayExpression(
    input?: Input.ArrayExpression | (Child<Kind.Expression | "attribute_item"> | Leaf | string)[],
  ): Built<"array_expression">;
  /**
   * Builds a `array_type`.
   *
   * ```text
   * [ ‹element› [; ‹length›] ]
   * ```
   *
   * Required: `element`.
   * Optional: `length`.
   */
  arrayType(input: Input.ArrayType): Built<"array_type">;
  /**
   * Builds a `assignment_expression`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   *
   * Required: `left`, `right`.
   */
  assignmentExpression(input: Input.AssignmentExpression): Built<"assignment_expression">;
  /**
   * Builds a `associated_type`.
   *
   * ```text
   * type ‹name› [‹typeParameters›] [‹bounds›] [where_clause] ;
   * ```
   *
   * Required: `name`.
   * Optional: `bounds`, `typeParameters`, `children`.
   */
  associatedType(input: Input.AssociatedType): Built<"associated_type">;
  /**
   * Builds a `async_block`.
   *
   * ```text
   * async [move] block
   * ```
   *
   * Required: `children`.
   * Keywords: `move`.
   */
  asyncBlock(input: Input.AsyncBlock | Child<"block">[]): Built<"async_block">;
  /**
   * Builds a `attribute`.
   *
   * ```text
   * (self | identifier | metavariable | super | crate | scoped_identifier) [= ‹value› | ‹arguments›]
   * ```
   *
   * Required: `children`.
   * Optional: `arguments`, `value`.
   */
  attribute(
    input:
      | Input.Attribute
      | (
          | Child<"crate" | "identifier" | "metavariable" | "scoped_identifier" | "self" | "super">
          | Leaf
          | string
        )[],
  ): Built<"attribute">;
  /**
   * Builds a `attribute_item`.
   *
   * ```text
   * # [ attribute ]
   * ```
   *
   * Required: `children`.
   */
  attributeItem(input: Input.AttributeItem | Child<"attribute">[]): Built<"attribute_item">;
  /**
   * Builds a `await_expression`.
   *
   * ```text
   * . await
   * ```
   *
   * Required: `children`.
   */
  awaitExpression(
    input: Input.AwaitExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"await_expression">;
  /**
   * Builds a `base_field_initializer`.
   *
   * ```text
   * ..
   * ```
   *
   * Required: `children`.
   */
  baseFieldInitializer(
    input: Input.BaseFieldInitializer | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"base_field_initializer">;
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
   * [label :] { [expression_statement…] }
   * ```
   *
   * Optional: `children`.
   */
  block(
    input?:
      | Input.Block
      | (
          | Child<Kind.DeclarationStatement | Kind.Expression | "expression_statement" | "label">
          | Leaf
          | string
        )[],
  ): Built<"block">;
  /**
   * Builds a `block_comment`.
   *
   * ```text
   * /* [(‹outer› | ‹inner›) [‹doc›]] *\/
   * ```
   *
   * Optional: `doc`, `inner`, `outer`.
   */
  blockComment(input?: Input.BlockComment): Built<"block_comment">;
  /**
   * A `boolean_literal`, from its text.
   *
   * ```text
   * (true | false)
   * ```
   */
  booleanLiteral(text?: string): Built<"boolean_literal">;
  /**
   * Builds a `bounded_type`.
   *
   * ```text
   * (lifetime | use_bounds) + (lifetime | use_bounds)
   * ```
   *
   * Required: `children`.
   */
  boundedType(
    input: Input.BoundedType | (Child<Kind.Type | "lifetime" | "use_bounds"> | Leaf | string)[],
  ): Built<"bounded_type">;
  /**
   * Builds a `bracketed_type`.
   *
   * ```text
   * < qualified_type >
   * ```
   *
   * Required: `children`.
   */
  bracketedType(
    input: Input.BracketedType | (Child<Kind.Type | "qualified_type"> | Leaf | string)[],
  ): Built<"bracketed_type">;
  /**
   * Builds a `break_expression`.
   *
   * ```text
   * break [label]
   * ```
   *
   * Optional: `children`.
   */
  breakExpression(
    input?: Input.BreakExpression | (Child<Kind.Expression | "label"> | Leaf | string)[],
  ): Built<"break_expression">;
  /**
   * Builds a `call_expression`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   *
   * Optional: `arguments`, `function`.
   */
  callExpression(input?: Input.CallExpression): Built<"call_expression">;
  /**
   * Builds a `captured_pattern`.
   *
   * ```text
   * identifier @
   * ```
   *
   * Required: `children`.
   */
  capturedPattern(
    input: Input.CapturedPattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"captured_pattern">;
  /**
   * Builds a `closure_expression`.
   *
   * ```text
   * [static] [async] [move] ‹parameters› ([-> ‹returnType›] ‹body› | ‹body›)
   * ```
   *
   * Required: `body`, `parameters`.
   * Optional: `returnType`.
   * Keywords: `async`, `move`, `static`.
   */
  closureExpression(input: Input.ClosureExpression): Built<"closure_expression">;
  /**
   * Builds a `closure_parameters`.
   *
   * ```text
   * | [parameter [, parameter…]] |
   * ```
   *
   * Optional: `children`.
   */
  closureParameters(
    input?: Input.ClosureParameters | (Child<Kind.Pattern | "parameter"> | Leaf | string)[],
  ): Built<"closure_parameters">;
  /**
   * Builds a `compound_assignment_expr`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  compoundAssignmentExpr(input: Input.CompoundAssignmentExpr): Built<"compound_assignment_expr">;
  /**
   * Builds a `const_block`.
   *
   * ```text
   * const ‹body›
   * ```
   *
   * Required: `body`.
   */
  constBlock(input: Input.ConstBlock): Built<"const_block">;
  /**
   * Builds a `const_item`.
   *
   * ```text
   * [visibility_modifier] const ‹name› : ‹type› [= ‹value›] ;
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `value`, `children`.
   */
  constItem(input: Input.ConstItem): Built<"const_item">;
  /**
   * Builds a `const_parameter`.
   *
   * ```text
   * const ‹name› : ‹type› [= ‹value›]
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `value`.
   */
  constParameter(input: Input.ConstParameter): Built<"const_parameter">;
  /**
   * Builds a `continue_expression`.
   *
   * ```text
   * continue [label]
   * ```
   *
   * Optional: `children`.
   */
  continueExpression(
    input?: Input.ContinueExpression | Child<"label">[],
  ): Built<"continue_expression">;
  /**
   * Builds a `declaration_list`.
   *
   * ```text
   * { }
   * ```
   *
   * Optional: `children`.
   */
  declarationList(
    input?: Input.DeclarationList | (Child<Kind.DeclarationStatement> | Leaf | string)[],
  ): Built<"declaration_list">;
  /**
   * Builds a `dynamic_type`.
   *
   * ```text
   * dyn ‹trait›
   * ```
   *
   * Required: `trait`.
   */
  dynamicType(input: Input.DynamicType): Built<"dynamic_type">;
  /**
   * Builds a `else_clause`.
   *
   * ```text
   * else (block | if_expression)
   * ```
   *
   * Required: `children`.
   */
  elseClause(input: Input.ElseClause | Child<"block" | "if_expression">[]): Built<"else_clause">;
  /**
   * A `empty_statement`, from its text.
   *
   * ```text
   * ;
   * ```
   */
  emptyStatement(text?: string): Built<"empty_statement">;
  /**
   * Builds a `enum_item`.
   *
   * ```text
   * [visibility_modifier] enum ‹name› [‹typeParameters›] [where_clause] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `typeParameters`, `children`.
   */
  enumItem(input: Input.EnumItem): Built<"enum_item">;
  /**
   * Builds a `enum_variant`.
   *
   * ```text
   * [visibility_modifier] ‹name› [‹body›] [= ‹value›]
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `value`, `children`.
   */
  enumVariant(input: Input.EnumVariant): Built<"enum_variant">;
  /**
   * Builds a `enum_variant_list`.
   *
   * ```text
   * { [[attribute_item…] enum_variant [, [attribute_item…] enum_variant…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  enumVariantList(
    input?: Input.EnumVariantList | Child<"attribute_item" | "enum_variant">[],
  ): Built<"enum_variant_list">;
  /**
   * Builds a `expression_statement`.
   *
   * ```text
   * (; | (unsafe_block | async_block | gen_block | try_block | block | if_expression | match_expression | while_expression | loop_expression | …
   * ```
   *
   * Required: `children`.
   */
  expressionStatement(
    input: Input.ExpressionStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"expression_statement">;
  /**
   * Builds a `extern_crate_declaration`.
   *
   * ```text
   * [visibility_modifier] extern crate ‹name› [as ‹alias›] ;
   * ```
   *
   * Required: `name`, `children`.
   * Optional: `alias`.
   */
  externCrateDeclaration(input: Input.ExternCrateDeclaration): Built<"extern_crate_declaration">;
  /**
   * Builds a `extern_modifier`.
   *
   * ```text
   * extern [string_literal]
   * ```
   *
   * Optional: `children`.
   */
  externModifier(
    input?: Input.ExternModifier | Child<"string_literal">[],
  ): Built<"extern_modifier">;
  /**
   * Builds a `field_declaration`.
   *
   * ```text
   * [visibility_modifier] ‹name› : ‹type›
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `children`.
   */
  fieldDeclaration(input: Input.FieldDeclaration): Built<"field_declaration">;
  /**
   * Builds a `field_declaration_list`.
   *
   * ```text
   * { [[attribute_item…] field_declaration [, [attribute_item…] field_declaration…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  fieldDeclarationList(
    input?: Input.FieldDeclarationList | Child<"attribute_item" | "field_declaration">[],
  ): Built<"field_declaration_list">;
  /**
   * Builds a `field_expression`.
   *
   * ```text
   * ‹value› . ‹field›
   * ```
   *
   * Required: `field`, `value`.
   */
  fieldExpression(input: Input.FieldExpression): Built<"field_expression">;
  /**
   * Builds a `field_initializer`.
   *
   * ```text
   * [attribute_item…] ‹field› : ‹value›
   * ```
   *
   * Required: `field`, `value`.
   * Optional: `children`.
   */
  fieldInitializer(input: Input.FieldInitializer): Built<"field_initializer">;
  /**
   * Builds a `field_initializer_list`.
   *
   * ```text
   * { [(shorthand_field_initializer | field_initializer | base_field_initializer) [, (shorthand_field_initializer | field_initializer | base_fi…
   * ```
   *
   * Optional: `children`.
   */
  fieldInitializerList(
    input?:
      | Input.FieldInitializerList
      | Child<"base_field_initializer" | "field_initializer" | "shorthand_field_initializer">[],
  ): Built<"field_initializer_list">;
  /**
   * Builds a `field_pattern`.
   *
   * ```text
   * [ref] [mutable_specifier] (‹name› | ‹name› : ‹pattern›)
   * ```
   *
   * Required: `name`.
   * Optional: `pattern`, `children`.
   * Keywords: `ref`.
   */
  fieldPattern(input: Input.FieldPattern): Built<"field_pattern">;
  /**
   * Builds a `for_expression`.
   *
   * ```text
   * [label :] for ‹pattern› in ‹value› ‹body›
   * ```
   *
   * Required: `body`, `pattern`, `value`.
   * Optional: `children`.
   */
  forExpression(input: Input.ForExpression): Built<"for_expression">;
  /**
   * Builds a `for_lifetimes`.
   *
   * ```text
   * for < lifetime [, lifetime…] [,] >
   * ```
   *
   * Required: `children`.
   */
  forLifetimes(input: Input.ForLifetimes | Child<"lifetime">[]): Built<"for_lifetimes">;
  /**
   * Builds a `foreign_mod_item`.
   *
   * ```text
   * [visibility_modifier] extern_modifier (; | ‹body›)
   * ```
   *
   * Required: `children`.
   * Optional: `body`.
   */
  foreignModItem(
    input: Input.ForeignModItem | Child<"extern_modifier" | "visibility_modifier">[],
  ): Built<"foreign_mod_item">;
  /**
   * A `fragment_specifier`, from its text.
   *
   * ```text
   * (block | expr | expr_2021 | ident | item | lifetime | literal | meta | pat | pat_param | path | stmt | tt | ty | vis)
   * ```
   */
  fragmentSpecifier(text?: string): Built<"fragment_specifier">;
  /**
   * Builds a `function_item`.
   *
   * ```text
   * [visibility_modifier] [function_modifiers] fn ‹name› [‹typeParameters›] ‹parameters› [-> ‹returnType›] [where_clause] ‹body›
   * ```
   *
   * Required: `body`, `name`.
   * Optional: `parameters`, `returnType`, `typeParameters`, `children`.
   */
  functionItem(input: Input.FunctionItem): Built<"function_item">;
  /**
   * Builds a `function_modifiers`.
   *
   * ```text
   * (async | default | const | unsafe | extern_modifier)…
   * ```
   *
   * Optional: `children`.
   * Keywords: `async`, `const`, `default`, `unsafe`.
   */
  functionModifiers(
    input?: Input.FunctionModifiers | Child<"extern_modifier">[],
  ): Built<"function_modifiers">;
  /**
   * Builds a `function_signature_item`.
   *
   * ```text
   * [visibility_modifier] [function_modifiers] fn ‹name› [‹typeParameters›] ‹parameters› [-> ‹returnType›] [where_clause] ;
   * ```
   *
   * Required: `name`.
   * Optional: `parameters`, `returnType`, `typeParameters`, `children`.
   */
  functionSignatureItem(input: Input.FunctionSignatureItem): Built<"function_signature_item">;
  /**
   * Builds a `function_type`.
   *
   * ```text
   * [for_lifetimes] (‹trait› | [function_modifiers] fn) ‹parameters› [-> ‹returnType›]
   * ```
   *
   * Optional: `parameters`, `returnType`, `trait`, `children`.
   * Keywords: `fn`.
   */
  functionType(
    input?: Input.FunctionType | Child<"for_lifetimes" | "function_modifiers">[],
  ): Built<"function_type">;
  /**
   * Builds a `gen_block`.
   *
   * ```text
   * gen [move] block
   * ```
   *
   * Required: `children`.
   * Keywords: `move`.
   */
  genBlock(input: Input.GenBlock | Child<"block">[]): Built<"gen_block">;
  /**
   * Builds a `generic_function`.
   *
   * ```text
   * ‹function› :: ‹typeArguments›
   * ```
   *
   * Required: `function`, `typeArguments`.
   */
  genericFunction(input: Input.GenericFunction): Built<"generic_function">;
  /**
   * Builds a `generic_pattern`.
   *
   * ```text
   * (identifier | scoped_identifier) :: ‹typeArguments›
   * ```
   *
   * Required: `typeArguments`, `children`.
   */
  genericPattern(input: Input.GenericPattern): Built<"generic_pattern">;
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
   * Builds a `generic_type_with_turbofish`.
   *
   * ```text
   * ‹type› :: ‹typeArguments›
   * ```
   *
   * Required: `type`, `typeArguments`.
   */
  genericTypeWithTurbofish(
    input: Input.GenericTypeWithTurbofish,
  ): Built<"generic_type_with_turbofish">;
  /**
   * Builds a `higher_ranked_trait_bound`.
   *
   * ```text
   * for ‹typeParameters› ‹type›
   * ```
   *
   * Required: `type`, `typeParameters`.
   */
  higherRankedTraitBound(input: Input.HigherRankedTraitBound): Built<"higher_ranked_trait_bound">;
  /**
   * Builds a `if_expression`.
   *
   * ```text
   * if ‹condition› ‹consequence› [‹alternative›]
   * ```
   *
   * Required: `condition`, `consequence`.
   * Optional: `alternative`.
   */
  ifExpression(input: Input.IfExpression): Built<"if_expression">;
  /**
   * Builds a `impl_item`.
   *
   * ```text
   * [unsafe] impl [‹typeParameters›] [[!] ‹trait› for] ‹type› [where_clause] (‹body› | ;)
   * ```
   *
   * Required: `type`.
   * Optional: `body`, `trait`, `typeParameters`, `children`.
   * Keywords: `!`, `unsafe`.
   */
  implItem(input: Input.ImplItem): Built<"impl_item">;
  /**
   * Builds a `index_expression`.
   *
   * ```text
   * [ ]
   * ```
   *
   * Required: `children`.
   */
  indexExpression(
    input: Input.IndexExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"index_expression">;
  /**
   * Builds a `inner_attribute_item`.
   *
   * ```text
   * # ! [ attribute ]
   * ```
   *
   * Required: `children`.
   */
  innerAttributeItem(
    input: Input.InnerAttributeItem | Child<"attribute">[],
  ): Built<"inner_attribute_item">;
  /**
   * A `inner_doc_comment_marker`, from its text.
   *
   * ```text
   * !
   * ```
   */
  innerDocCommentMarker(text?: string): Built<"inner_doc_comment_marker">;
  /**
   * Builds a `label`.
   *
   * ```text
   * ' identifier
   * ```
   *
   * Required: `children`.
   */
  label(input: Input.Label | (Child<"identifier"> | Leaf | string)[]): Built<"label">;
  /**
   * Builds a `let_chain`.
   *
   * ```text
   * ((((&& let_condition | && | let_condition && | let_condition && let_condition) && let_condition | (&& let_condition | && | let_condition &&…
   * ```
   *
   * Required: `children`.
   */
  letChain(
    input: Input.LetChain | (Child<Kind.Expression | "let_condition"> | Leaf | string)[],
  ): Built<"let_chain">;
  /**
   * Builds a `let_condition`.
   *
   * ```text
   * let ‹pattern› = ‹value›
   * ```
   *
   * Required: `pattern`, `value`.
   */
  letCondition(input: Input.LetCondition): Built<"let_condition">;
  /**
   * Builds a `let_declaration`.
   *
   * ```text
   * let [mutable_specifier] ‹pattern› [: ‹type›] [= ‹value›] [else ‹alternative›] ;
   * ```
   *
   * Required: `pattern`.
   * Optional: `alternative`, `type`, `value`, `children`.
   */
  letDeclaration(input: Input.LetDeclaration): Built<"let_declaration">;
  /**
   * Builds a `lifetime`.
   *
   * ```text
   * ' identifier
   * ```
   *
   * Required: `children`.
   */
  lifetime(input: Input.Lifetime | (Child<"identifier"> | Leaf | string)[]): Built<"lifetime">;
  /**
   * Builds a `lifetime_parameter`.
   *
   * ```text
   * ‹name› [‹bounds›]
   * ```
   *
   * Required: `name`.
   * Optional: `bounds`.
   */
  lifetimeParameter(input: Input.LifetimeParameter): Built<"lifetime_parameter">;
  /**
   * Builds a `line_comment`.
   *
   * ```text
   * // (‹text› ‹text› | (‹outer› | ‹inner›) ‹doc› | ‹text›)
   * ```
   *
   * Optional: `doc`, `inner`, `outer`.
   */
  lineComment(input?: Input.LineComment): Built<"line_comment">;
  /**
   * Builds a `loop_expression`.
   *
   * ```text
   * [label :] loop ‹body›
   * ```
   *
   * Required: `body`.
   * Optional: `children`.
   */
  loopExpression(input: Input.LoopExpression): Built<"loop_expression">;
  /**
   * Builds a `macro_definition`.
   *
   * ```text
   * macro_rules! ‹name› (( [macro_rule ;…] [macro_rule] ) ; | [ [macro_rule ;…] [macro_rule] ] ; | { [macro_rule ;…] [macro_rule] })
   * ```
   *
   * Required: `name`.
   * Optional: `children`.
   */
  macroDefinition(input: Input.MacroDefinition): Built<"macro_definition">;
  /**
   * Builds a `macro_invocation`.
   *
   * ```text
   * ‹macro› ! token_tree
   * ```
   *
   * Required: `macro`, `children`.
   */
  macroInvocation(input: Input.MacroInvocation): Built<"macro_invocation">;
  /**
   * Builds a `macro_rule`.
   *
   * ```text
   * ‹left› => ‹right›
   * ```
   *
   * Required: `left`, `right`.
   */
  macroRule(input: Input.MacroRule): Built<"macro_rule">;
  /**
   * Builds a `match_arm`.
   *
   * ```text
   * [(attribute_item | inner_attribute_item)…] ‹pattern› => (‹value› , | ‹value›)
   * ```
   *
   * Required: `pattern`, `value`.
   * Optional: `children`.
   */
  matchArm(input: Input.MatchArm): Built<"match_arm">;
  /**
   * Builds a `match_block`.
   *
   * ```text
   * { [[match_arm…] match_arm] }
   * ```
   *
   * Optional: `children`.
   */
  matchBlock(input?: Input.MatchBlock | Child<"match_arm">[]): Built<"match_block">;
  /**
   * Builds a `match_expression`.
   *
   * ```text
   * match ‹value› ‹body›
   * ```
   *
   * Required: `value`.
   * Optional: `body`.
   */
  matchExpression(input: Input.MatchExpression): Built<"match_expression">;
  /**
   * Builds a `match_pattern`.
   *
   * ```text
   * [if ‹condition›]
   * ```
   *
   * Required: `children`.
   * Optional: `condition`.
   */
  matchPattern(
    input: Input.MatchPattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"match_pattern">;
  /**
   * Builds a `mod_item`.
   *
   * ```text
   * [visibility_modifier] mod ‹name› (; | ‹body›)
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   */
  modItem(input: Input.ModItem): Built<"mod_item">;
  /**
   * Builds a `mut_pattern`.
   *
   * ```text
   * mutable_specifier
   * ```
   *
   * Required: `children`.
   */
  mutPattern(
    input: Input.MutPattern | (Child<Kind.Pattern | "mutable_specifier"> | Leaf | string)[],
  ): Built<"mut_pattern">;
  /**
   * Builds a `negative_literal`.
   *
   * ```text
   * - integer_literal
   * ```
   *
   * Required: `children`.
   */
  negativeLiteral(
    input: Input.NegativeLiteral | (Child<"float_literal" | "integer_literal"> | Leaf | string)[],
  ): Built<"negative_literal">;
  /**
   * A `never_type`, from its text.
   *
   * ```text
   * !
   * ```
   */
  neverType(text?: string): Built<"never_type">;
  /**
   * Builds a `or_pattern`.
   *
   * ```text
   * |
   * ```
   *
   * Required: `children`.
   */
  orPattern(input: Input.OrPattern | (Child<Kind.Pattern> | Leaf | string)[]): Built<"or_pattern">;
  /**
   * Builds a `ordered_field_declaration_list`.
   *
   * ```text
   * ( [[attribute_item…] [visibility_modifier] ‹type› [, [attribute_item…] [visibility_modifier] ‹type›…]] [,] )
   * ```
   *
   * Optional: `type`, `children`.
   */
  orderedFieldDeclarationList(
    input?: Input.OrderedFieldDeclarationList | Child<"attribute_item" | "visibility_modifier">[],
  ): Built<"ordered_field_declaration_list">;
  /**
   * A `outer_doc_comment_marker`, from its text.
   *
   * ```text
   * /
   * ```
   */
  outerDocCommentMarker(text?: string): Built<"outer_doc_comment_marker">;
  /**
   * Builds a `parameter`.
   *
   * ```text
   * [mutable_specifier] ‹pattern› : ‹type›
   * ```
   *
   * Required: `pattern`, `type`.
   * Optional: `children`.
   */
  parameter(input: Input.Parameter): Built<"parameter">;
  /**
   * Builds a `parameters`.
   *
   * ```text
   * ( [[attribute_item] (parameter | self_parameter | variadic_parameter | _) [, [attribute_item] (parameter | self_parameter | variadic_parame…
   * ```
   *
   * Optional: `children`.
   */
  parameters(
    input?:
      | Input.Parameters
      | (
          | Child<
              Kind.Type | "attribute_item" | "parameter" | "self_parameter" | "variadic_parameter"
            >
          | Leaf
          | string
        )[],
  ): Built<"parameters">;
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
   * Builds a `pointer_type`.
   *
   * ```text
   * * (const | mutable_specifier) ‹type›
   * ```
   *
   * Required: `type`.
   * Optional: `children`.
   * Keywords: `const`.
   */
  pointerType(input: Input.PointerType): Built<"pointer_type">;
  /**
   * Builds a `qualified_type`.
   *
   * ```text
   * ‹type› as ‹alias›
   * ```
   *
   * Required: `alias`, `type`.
   */
  qualifiedType(input: Input.QualifiedType): Built<"qualified_type">;
  /**
   * Builds a `range_expression`.
   *
   * ```text
   * ((.. | ... | ..=) | ..)
   * ```
   *
   * Optional: `children`.
   * Keywords: `...`.
   */
  rangeExpression(
    input?: Input.RangeExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"range_expression">;
  /**
   * Builds a `range_pattern`.
   *
   * ```text
   * (‹left› ((... | ..= | ..) ‹right› | ..) | (..= | ..) ‹right›)
   * ```
   *
   * Optional: `left`, `right`.
   * Keywords: `...`.
   */
  rangePattern(input?: Input.RangePattern): Built<"range_pattern">;
  /**
   * Builds a `raw_string_literal`.
   *
   * ```text
   * string_content
   * ```
   *
   * Required: `children`.
   */
  rawStringLiteral(
    input: Input.RawStringLiteral | (Child<"string_content"> | Leaf | string)[],
  ): Built<"raw_string_literal">;
  /**
   * Builds a `ref_pattern`.
   *
   * ```text
   * ref
   * ```
   *
   * Required: `children`.
   */
  refPattern(
    input: Input.RefPattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"ref_pattern">;
  /**
   * Builds a `reference_expression`.
   *
   * ```text
   * & (raw (const | mutable_specifier) | [mutable_specifier]) ‹value›
   * ```
   *
   * Required: `value`.
   * Optional: `children`.
   * Keywords: `const`, `raw`.
   */
  referenceExpression(input: Input.ReferenceExpression): Built<"reference_expression">;
  /**
   * Builds a `reference_pattern`.
   *
   * ```text
   * & [mutable_specifier]
   * ```
   *
   * Required: `children`.
   */
  referencePattern(
    input: Input.ReferencePattern | (Child<Kind.Pattern | "mutable_specifier"> | Leaf | string)[],
  ): Built<"reference_pattern">;
  /**
   * Builds a `reference_type`.
   *
   * ```text
   * & [lifetime] [mutable_specifier] ‹type›
   * ```
   *
   * Required: `type`.
   * Optional: `children`.
   */
  referenceType(input: Input.ReferenceType): Built<"reference_type">;
  /**
   * A `remaining_field_pattern`, from its text.
   *
   * ```text
   * ..
   * ```
   */
  remainingFieldPattern(text?: string): Built<"remaining_field_pattern">;
  /**
   * Builds a `removed_trait_bound`.
   *
   * ```text
   * ?
   * ```
   *
   * Required: `children`.
   */
  removedTraitBound(
    input: Input.RemovedTraitBound | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"removed_trait_bound">;
  /**
   * Builds a `return_expression`.
   *
   * ```text
   * return
   * ```
   *
   * Optional: `children`.
   * Keywords: `return`.
   */
  returnExpression(
    input?: Input.ReturnExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"return_expression">;
  /**
   * Builds a `scoped_identifier`.
   *
   * ```text
   * [‹path›] :: ‹name›
   * ```
   *
   * Required: `name`.
   * Optional: `path`.
   */
  scopedIdentifier(input: Input.ScopedIdentifier): Built<"scoped_identifier">;
  /**
   * Builds a `scoped_type_identifier`.
   *
   * ```text
   * [‹path›] :: ‹name›
   * ```
   *
   * Required: `name`.
   * Optional: `path`.
   */
  scopedTypeIdentifier(input: Input.ScopedTypeIdentifier): Built<"scoped_type_identifier">;
  /**
   * Builds a `scoped_use_list`.
   *
   * ```text
   * [‹path›] :: ‹list›
   * ```
   *
   * Optional: `list`, `path`.
   */
  scopedUseList(input?: Input.ScopedUseList): Built<"scoped_use_list">;
  /**
   * Builds a `self_parameter`.
   *
   * ```text
   * [&] [lifetime] [mutable_specifier] self
   * ```
   *
   * Required: `children`.
   */
  selfParameter(
    input:
      | Input.SelfParameter
      | (Child<"lifetime" | "mutable_specifier" | "self"> | Leaf | string)[],
  ): Built<"self_parameter">;
  /**
   * Builds a `shorthand_field_initializer`.
   *
   * ```text
   * [attribute_item…] identifier
   * ```
   *
   * Required: `children`.
   */
  shorthandFieldInitializer(
    input:
      | Input.ShorthandFieldInitializer
      | (Child<"attribute_item" | "identifier"> | Leaf | string)[],
  ): Built<"shorthand_field_initializer">;
  /**
   * Builds a `slice_pattern`.
   *
   * ```text
   * [ [[,…]] [,] ]
   * ```
   *
   * Optional: `children`.
   */
  slicePattern(
    input?: Input.SlicePattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"slice_pattern">;
  /**
   * Builds a `source_file`.
   *
   * ```text
   * [shebang] [expression_statement…]
   * ```
   *
   * Optional: `children`.
   */
  sourceFile(
    input?:
      | Input.SourceFile
      | (Child<Kind.DeclarationStatement | "expression_statement" | "shebang"> | Leaf | string)[],
  ): Built<"source_file">;
  /**
   * Builds a `static_item`.
   *
   * ```text
   * [visibility_modifier] static [ref] [mutable_specifier] ‹name› : ‹type› [= ‹value›] ;
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `value`, `children`.
   * Keywords: `ref`.
   */
  staticItem(input: Input.StaticItem): Built<"static_item">;
  /**
   * Builds a `string_literal`.
   *
   * ```text
   * " [escape_sequence…] "
   * ```
   *
   * Optional: `children`.
   */
  stringLiteral(
    input?: Input.StringLiteral | (Child<"escape_sequence" | "string_content"> | Leaf | string)[],
  ): Built<"string_literal">;
  /**
   * Builds a `struct_expression`.
   *
   * ```text
   * ‹name› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`.
   */
  structExpression(input: Input.StructExpression): Built<"struct_expression">;
  /**
   * Builds a `struct_item`.
   *
   * ```text
   * [visibility_modifier] struct ‹name› [‹typeParameters›] ([where_clause] ‹body› | ‹body› [where_clause] ; | ;)
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `typeParameters`, `children`.
   */
  structItem(input: Input.StructItem): Built<"struct_item">;
  /**
   * Builds a `struct_pattern`.
   *
   * ```text
   * ‹type› { [(field_pattern | remaining_field_pattern) [, (field_pattern | remaining_field_pattern)…]] [,] }
   * ```
   *
   * Required: `type`.
   * Optional: `children`.
   */
  structPattern(input: Input.StructPattern): Built<"struct_pattern">;
  /**
   * Builds a `token_binding_pattern`.
   *
   * ```text
   * ‹name› : ‹type›
   * ```
   *
   * Required: `name`, `type`.
   */
  tokenBindingPattern(input: Input.TokenBindingPattern): Built<"token_binding_pattern">;
  /**
   * Builds a `token_repetition`.
   *
   * ```text
   * $ ( [(token_tree | token_repetition | metavariable | (identifier | mutable_specifier | self | super | crate | primitive_type | (+ | - | * |…
   * ```
   *
   * Optional: `children`.
   * Keywords: `*`, `?`, `as`, `async`, `await`, `break`, `const`, `continue`, `default`, `enum`, `fn`, `for`, `gen`, `if`, `impl`, `let`, `loop`, `match`, `mod`, `pub`, `return`, `static`, `struct`, `trait`, `type`, `union`, `unsafe`, `use`, `where`, `while`.
   */
  tokenRepetition(
    input?:
      | Input.TokenRepetition
      | (
          | Child<
              | Kind.Literal
              | "crate"
              | "identifier"
              | "metavariable"
              | "mutable_specifier"
              | "primitive_type"
              | "self"
              | "super"
              | "token_repetition"
              | "token_tree"
            >
          | Leaf
          | string
        )[],
  ): Built<"token_repetition">;
  /**
   * Builds a `token_repetition_pattern`.
   *
   * ```text
   * $ ( [(token_tree_pattern | token_repetition_pattern | token_binding_pattern | metavariable | (identifier | mutable_specifier | self | super…
   * ```
   *
   * Optional: `children`.
   * Keywords: `*`, `?`, `as`, `async`, `await`, `break`, `const`, `continue`, `default`, `enum`, `fn`, `for`, `gen`, `if`, `impl`, `let`, `loop`, `match`, `mod`, `pub`, `return`, `static`, `struct`, `trait`, `type`, `union`, `unsafe`, `use`, `where`, `while`.
   */
  tokenRepetitionPattern(
    input?:
      | Input.TokenRepetitionPattern
      | (
          | Child<
              | Kind.Literal
              | "crate"
              | "identifier"
              | "metavariable"
              | "mutable_specifier"
              | "primitive_type"
              | "self"
              | "super"
              | "token_binding_pattern"
              | "token_repetition_pattern"
              | "token_tree_pattern"
            >
          | Leaf
          | string
        )[],
  ): Built<"token_repetition_pattern">;
  /**
   * Builds a `token_tree`.
   *
   * ```text
   * (( [(token_tree | token_repetition | metavariable | (identifier | mutable_specifier | self | super | crate | primitive_type | (+ | - | * | …
   * ```
   *
   * Optional: `children`.
   * Keywords: `as`, `async`, `await`, `break`, `const`, `continue`, `default`, `enum`, `fn`, `for`, `gen`, `if`, `impl`, `let`, `loop`, `match`, `mod`, `pub`, `return`, `static`, `struct`, `trait`, `type`, `union`, `unsafe`, `use`, `where`, `while`.
   */
  tokenTree(
    input?:
      | Input.TokenTree
      | (
          | Child<
              | Kind.Literal
              | "crate"
              | "identifier"
              | "metavariable"
              | "mutable_specifier"
              | "primitive_type"
              | "self"
              | "super"
              | "token_repetition"
              | "token_tree"
            >
          | Leaf
          | string
        )[],
  ): Built<"token_tree">;
  /**
   * Builds a `token_tree_pattern`.
   *
   * ```text
   * (( [(token_tree_pattern | token_repetition_pattern | token_binding_pattern | metavariable | (identifier | mutable_specifier | self | super …
   * ```
   *
   * Optional: `children`.
   * Keywords: `as`, `async`, `await`, `break`, `const`, `continue`, `default`, `enum`, `fn`, `for`, `gen`, `if`, `impl`, `let`, `loop`, `match`, `mod`, `pub`, `return`, `static`, `struct`, `trait`, `type`, `union`, `unsafe`, `use`, `where`, `while`.
   */
  tokenTreePattern(
    input?:
      | Input.TokenTreePattern
      | (
          | Child<
              | Kind.Literal
              | "crate"
              | "identifier"
              | "metavariable"
              | "mutable_specifier"
              | "primitive_type"
              | "self"
              | "super"
              | "token_binding_pattern"
              | "token_repetition_pattern"
              | "token_tree_pattern"
            >
          | Leaf
          | string
        )[],
  ): Built<"token_tree_pattern">;
  /**
   * Builds a `trait_bounds`.
   *
   * ```text
   * : (lifetime | higher_ranked_trait_bound) [+ (lifetime | higher_ranked_trait_bound)…]
   * ```
   *
   * Required: `children`.
   */
  traitBounds(
    input:
      | Input.TraitBounds
      | (Child<Kind.Type | "higher_ranked_trait_bound" | "lifetime"> | Leaf | string)[],
  ): Built<"trait_bounds">;
  /**
   * Builds a `trait_item`.
   *
   * ```text
   * [visibility_modifier] [unsafe] trait ‹name› [‹typeParameters›] [‹bounds›] [where_clause] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `bounds`, `typeParameters`, `children`.
   * Keywords: `unsafe`.
   */
  traitItem(input: Input.TraitItem): Built<"trait_item">;
  /**
   * Builds a `try_block`.
   *
   * ```text
   * try block
   * ```
   *
   * Required: `children`.
   */
  tryBlock(input: Input.TryBlock | Child<"block">[]): Built<"try_block">;
  /**
   * Builds a `try_expression`.
   *
   * ```text
   * ?
   * ```
   *
   * Required: `children`.
   */
  tryExpression(
    input: Input.TryExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"try_expression">;
  /**
   * Builds a `tuple_expression`.
   *
   * ```text
   * ( [attribute_item…] , [,…] )
   * ```
   *
   * Required: `children`.
   */
  tupleExpression(
    input: Input.TupleExpression | (Child<Kind.Expression | "attribute_item"> | Leaf | string)[],
  ): Built<"tuple_expression">;
  /**
   * Builds a `tuple_pattern`.
   *
   * ```text
   * ( [closure_expression [, closure_expression…]] [,] )
   * ```
   *
   * Optional: `children`.
   */
  tuplePattern(
    input?: Input.TuplePattern | (Child<Kind.Pattern | "closure_expression"> | Leaf | string)[],
  ): Built<"tuple_pattern">;
  /**
   * Builds a `tuple_struct_pattern`.
   *
   * ```text
   * ‹type› ( [[,…]] [,] )
   * ```
   *
   * Required: `type`.
   * Optional: `children`.
   */
  tupleStructPattern(input: Input.TupleStructPattern): Built<"tuple_struct_pattern">;
  /**
   * Builds a `tuple_type`.
   *
   * ```text
   * ( [,…] [,] )
   * ```
   *
   * Required: `children`.
   */
  tupleType(input: Input.TupleType | (Child<Kind.Type> | Leaf | string)[]): Built<"tuple_type">;
  /**
   * Builds a `type_arguments`.
   *
   * ```text
   * < (type_binding | lifetime | block) [trait_bounds] [, (type_binding | lifetime | block) [trait_bounds]…] [,] >
   * ```
   *
   * Required: `children`.
   */
  typeArguments(
    input:
      | Input.TypeArguments
      | (
          | Child<Kind.Literal | Kind.Type | "block" | "lifetime" | "trait_bounds" | "type_binding">
          | Leaf
          | string
        )[],
  ): Built<"type_arguments">;
  /**
   * Builds a `type_binding`.
   *
   * ```text
   * ‹name› [‹typeArguments›] = ‹type›
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `typeArguments`.
   */
  typeBinding(input: Input.TypeBinding): Built<"type_binding">;
  /**
   * Builds a `type_cast_expression`.
   *
   * ```text
   * ‹value› as ‹type›
   * ```
   *
   * Required: `type`, `value`.
   */
  typeCastExpression(input: Input.TypeCastExpression): Built<"type_cast_expression">;
  /**
   * Builds a `type_item`.
   *
   * ```text
   * [visibility_modifier] type ‹name› [‹typeParameters›] [where_clause] = ‹type› [where_clause] ;
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `typeParameters`, `children`.
   */
  typeItem(input: Input.TypeItem): Built<"type_item">;
  /**
   * Builds a `type_parameter`.
   *
   * ```text
   * ‹name› [‹bounds›] [= ‹defaultType›]
   * ```
   *
   * Required: `name`.
   * Optional: `bounds`, `defaultType`.
   */
  typeParameter(input: Input.TypeParameter): Built<"type_parameter">;
  /**
   * Builds a `type_parameters`.
   *
   * ```text
   * < [attribute_item…] (metavariable | type_parameter | lifetime_parameter | const_parameter) [, [attribute_item…] (metavariable | type_parame…
   * ```
   *
   * Required: `children`.
   */
  typeParameters(
    input:
      | Input.TypeParameters
      | (
          | Child<
              | "attribute_item"
              | "const_parameter"
              | "lifetime_parameter"
              | "metavariable"
              | "type_parameter"
            >
          | Leaf
          | string
        )[],
  ): Built<"type_parameters">;
  /**
   * Builds a `unary_expression`.
   *
   * ```text
   * (- | * | !)
   * ```
   *
   * Required: `children`.
   * Keywords: `!`, `*`.
   */
  unaryExpression(
    input: Input.UnaryExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"unary_expression">;
  /**
   * Builds a `union_item`.
   *
   * ```text
   * [visibility_modifier] union ‹name› [‹typeParameters›] [where_clause] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `typeParameters`, `children`.
   */
  unionItem(input: Input.UnionItem): Built<"union_item">;
  /**
   * A `unit_expression`, from its text.
   *
   * ```text
   * ( )
   * ```
   */
  unitExpression(text?: string): Built<"unit_expression">;
  /**
   * A `unit_type`, from its text.
   *
   * ```text
   * ( )
   * ```
   */
  unitType(text?: string): Built<"unit_type">;
  /**
   * Builds a `unsafe_block`.
   *
   * ```text
   * unsafe block
   * ```
   *
   * Required: `children`.
   */
  unsafeBlock(input: Input.UnsafeBlock | Child<"block">[]): Built<"unsafe_block">;
  /**
   * Builds a `use_as_clause`.
   *
   * ```text
   * ‹path› as ‹alias›
   * ```
   *
   * Required: `alias`, `path`.
   */
  useAsClause(input: Input.UseAsClause): Built<"use_as_clause">;
  /**
   * Builds a `use_bounds`.
   *
   * ```text
   * use < [(lifetime | type_identifier) [, (lifetime | type_identifier)…]] [,] >
   * ```
   *
   * Optional: `children`.
   */
  useBounds(
    input?: Input.UseBounds | (Child<"lifetime" | "type_identifier"> | Leaf | string)[],
  ): Built<"use_bounds">;
  /**
   * Builds a `use_declaration`.
   *
   * ```text
   * [visibility_modifier] use ‹argument› ;
   * ```
   *
   * Optional: `argument`, `children`.
   */
  useDeclaration(
    input?: Input.UseDeclaration | Child<"visibility_modifier">[],
  ): Built<"use_declaration">;
  /**
   * Builds a `use_list`.
   *
   * ```text
   * { [((self | identifier | metavariable | super | crate | scoped_identifier) | use_as_clause | use_list | scoped_use_list | use_wildcard) [, …
   * ```
   *
   * Optional: `children`.
   */
  useList(
    input?:
      | Input.UseList
      | (
          | Child<
              | "crate"
              | "identifier"
              | "metavariable"
              | "scoped_identifier"
              | "scoped_use_list"
              | "self"
              | "super"
              | "use_as_clause"
              | "use_list"
              | "use_wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"use_list">;
  /**
   * Builds a `use_wildcard`.
   *
   * ```text
   * [[self | identifier | metavariable | super | crate | scoped_identifier] ::] *
   * ```
   *
   * Optional: `children`.
   */
  useWildcard(
    input?:
      | Input.UseWildcard
      | (
          | Child<"crate" | "identifier" | "metavariable" | "scoped_identifier" | "self" | "super">
          | Leaf
          | string
        )[],
  ): Built<"use_wildcard">;
  /**
   * Builds a `variadic_parameter`.
   *
   * ```text
   * [mutable_specifier] [‹pattern› :] ...
   * ```
   *
   * Optional: `pattern`, `children`.
   */
  variadicParameter(
    input?: Input.VariadicParameter | (Child<"mutable_specifier"> | Leaf | string)[],
  ): Built<"variadic_parameter">;
  /**
   * Builds a `visibility_modifier`.
   *
   * ```text
   * (crate | pub [ (self | super | crate | in (self | identifier | metavariable | super | crate | scoped_identifier)) ])
   * ```
   *
   * Optional: `children`.
   * Keywords: `in`, `pub`.
   */
  visibilityModifier(
    input?:
      | Input.VisibilityModifier
      | (
          | Child<"crate" | "identifier" | "metavariable" | "scoped_identifier" | "self" | "super">
          | Leaf
          | string
        )[],
  ): Built<"visibility_modifier">;
  /**
   * Builds a `where_clause`.
   *
   * ```text
   * where [where_predicate [, where_predicate…] [,]]
   * ```
   *
   * Optional: `children`.
   */
  whereClause(input?: Input.WhereClause | Child<"where_predicate">[]): Built<"where_clause">;
  /**
   * Builds a `where_predicate`.
   *
   * ```text
   * ‹left› ‹bounds›
   * ```
   *
   * Required: `bounds`, `left`.
   */
  wherePredicate(input: Input.WherePredicate): Built<"where_predicate">;
  /**
   * Builds a `while_expression`.
   *
   * ```text
   * [label :] while ‹condition› ‹body›
   * ```
   *
   * Required: `body`, `condition`.
   * Optional: `children`.
   */
  whileExpression(input: Input.WhileExpression): Built<"while_expression">;
  /**
   * Builds a `yield_expression`.
   *
   * ```text
   * yield
   * ```
   *
   * Optional: `children`.
   * Keywords: `yield`.
   */
  yieldExpression(
    input?: Input.YieldExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"yield_expression">;
  /**
   * A `char_literal`, from its text.
   *
   * ```text
   * [b] ' [\ ‹text› | ‹text›] '
   * ```
   */
  charLiteral(text?: string): Built<"char_literal">;
  /** A `crate`, from its text. */
  crate(text?: string): Built<"crate">;
  /** A `doc_comment`, from its text. */
  docComment(text?: string): Built<"doc_comment">;
  /**
   * A `escape_sequence`, from its text.
   *
   * ```text
   * \ ‹text›
   * ```
   */
  escapeSequence(text?: string): Built<"escape_sequence">;
  /**
   * A `field_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  fieldIdentifier(text?: string): Built<"field_identifier">;
  /** A `float_literal`, from its text. */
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
   * A `integer_literal`, from its text.
   *
   * ```text
   * ‹text› [u8 | i8 | u16 | i16 | u32 | i32 | u64 | i64 | u128 | i128 | isize | usize | f32 | f64]
   * ```
   */
  integerLiteral(text?: string): Built<"integer_literal">;
  /**
   * A `metavariable`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  metavariable(text?: string): Built<"metavariable">;
  /**
   * A `mutable_specifier`, from its text.
   *
   * ```text
   * mut
   * ```
   */
  mutableSpecifier(text?: string): Built<"mutable_specifier">;
  /**
   * A `primitive_type`, from its text.
   *
   * ```text
   * (u8 | i8 | u16 | i16 | u32 | i32 | u64 | i64 | u128 | i128 | isize | usize | f32 | f64 | bool | str | char)
   * ```
   */
  primitiveType(text?: string): Built<"primitive_type">;
  /** A `self`, from its text. */
  self(text?: string): Built<"self">;
  /**
   * A `shebang`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  shebang(text?: string): Built<"shebang">;
  /**
   * A `shorthand_field_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  shorthandFieldIdentifier(text?: string): Built<"shorthand_field_identifier">;
  /** A `string_content`, from its text. */
  stringContent(text?: string): Built<"string_content">;
  /** A `super`, from its text. */
  super(text?: string): Built<"super">;
  /**
   * A `type_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  typeIdentifier(text?: string): Built<"type_identifier">;
}
