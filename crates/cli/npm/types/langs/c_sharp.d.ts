// Auto-generated from tree-sitter-c_sharp
/* eslint-disable */
/* prettier-ignore */
type c_sharpTypes = {"declaration":{"type":"declaration","named":true,"subtypes":[{"type":"class_declaration","named":true},{"type":"constructor_declaration","named":true},{"type":"conversion_operator_declaration","named":true},{"type":"delegate_declaration","named":true},{"type":"destructor_declaration","named":true},{"type":"enum_declaration","named":true},{"type":"event_declaration","named":true},{"type":"event_field_declaration","named":true},{"type":"field_declaration","named":true},{"type":"indexer_declaration","named":true},{"type":"interface_declaration","named":true},{"type":"method_declaration","named":true},{"type":"namespace_declaration","named":true},{"type":"operator_declaration","named":true},{"type":"preproc_if","named":true},{"type":"property_declaration","named":true},{"type":"record_declaration","named":true},{"type":"struct_declaration","named":true},{"type":"using_directive","named":true}]},"expression":{"type":"expression","named":true,"subtypes":[{"type":"lvalue_expression","named":true},{"type":"non_lvalue_expression","named":true}]},"literal":{"type":"literal","named":true,"subtypes":[{"type":"boolean_literal","named":true},{"type":"character_literal","named":true},{"type":"integer_literal","named":true},{"type":"null_literal","named":true},{"type":"raw_string_literal","named":true},{"type":"real_literal","named":true},{"type":"string_literal","named":true},{"type":"verbatim_string_literal","named":true}]},"lvalue_expression":{"type":"lvalue_expression","named":true,"subtypes":[{"type":"element_access_expression","named":true},{"type":"element_binding_expression","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"member_access_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"prefix_unary_expression","named":true},{"type":"tuple_expression","named":true}]},"non_lvalue_expression":{"type":"non_lvalue_expression","named":true,"subtypes":[{"type":"anonymous_method_expression","named":true},{"type":"anonymous_object_creation_expression","named":true},{"type":"array_creation_expression","named":true},{"type":"as_expression","named":true},{"type":"assignment_expression","named":true},{"type":"await_expression","named":true},{"type":"binary_expression","named":true},{"type":"cast_expression","named":true},{"type":"checked_expression","named":true},{"type":"conditional_access_expression","named":true},{"type":"conditional_expression","named":true},{"type":"default_expression","named":true},{"type":"implicit_array_creation_expression","named":true},{"type":"implicit_object_creation_expression","named":true},{"type":"implicit_stackalloc_expression","named":true},{"type":"initializer_expression","named":true},{"type":"interpolated_string_expression","named":true},{"type":"invocation_expression","named":true},{"type":"is_expression","named":true},{"type":"is_pattern_expression","named":true},{"type":"lambda_expression","named":true},{"type":"literal","named":true},{"type":"makeref_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"postfix_unary_expression","named":true},{"type":"prefix_unary_expression","named":true},{"type":"preproc_if","named":true},{"type":"query_expression","named":true},{"type":"range_expression","named":true},{"type":"ref_expression","named":true},{"type":"reftype_expression","named":true},{"type":"refvalue_expression","named":true},{"type":"sizeof_expression","named":true},{"type":"stackalloc_expression","named":true},{"type":"switch_expression","named":true},{"type":"throw_expression","named":true},{"type":"typeof_expression","named":true},{"type":"with_expression","named":true}]},"pattern":{"type":"pattern","named":true,"subtypes":[{"type":"and_pattern","named":true},{"type":"constant_pattern","named":true},{"type":"declaration_pattern","named":true},{"type":"discard","named":true},{"type":"list_pattern","named":true},{"type":"negated_pattern","named":true},{"type":"or_pattern","named":true},{"type":"parenthesized_pattern","named":true},{"type":"recursive_pattern","named":true},{"type":"relational_pattern","named":true},{"type":"type_pattern","named":true},{"type":"var_pattern","named":true}]},"statement":{"type":"statement","named":true,"subtypes":[{"type":"block","named":true},{"type":"break_statement","named":true},{"type":"checked_statement","named":true},{"type":"continue_statement","named":true},{"type":"do_statement","named":true},{"type":"empty_statement","named":true},{"type":"expression_statement","named":true},{"type":"fixed_statement","named":true},{"type":"for_statement","named":true},{"type":"foreach_statement","named":true},{"type":"goto_statement","named":true},{"type":"if_statement","named":true},{"type":"labeled_statement","named":true},{"type":"local_declaration_statement","named":true},{"type":"local_function_statement","named":true},{"type":"lock_statement","named":true},{"type":"preproc_if","named":true},{"type":"return_statement","named":true},{"type":"switch_statement","named":true},{"type":"throw_statement","named":true},{"type":"try_statement","named":true},{"type":"unsafe_statement","named":true},{"type":"using_statement","named":true},{"type":"while_statement","named":true},{"type":"yield_statement","named":true}]},"type":{"type":"type","named":true,"subtypes":[{"type":"alias_qualified_name","named":true},{"type":"array_type","named":true},{"type":"function_pointer_type","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"implicit_type","named":true},{"type":"nullable_type","named":true},{"type":"pointer_type","named":true},{"type":"predefined_type","named":true},{"type":"qualified_name","named":true},{"type":"ref_type","named":true},{"type":"scoped_type","named":true},{"type":"tuple_type","named":true}]},"type_declaration":{"type":"type_declaration","named":true,"subtypes":[{"type":"class_declaration","named":true},{"type":"delegate_declaration","named":true},{"type":"enum_declaration","named":true},{"type":"interface_declaration","named":true},{"type":"record_declaration","named":true},{"type":"struct_declaration","named":true}]},"accessor_declaration":{"type":"accessor_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"arrow_expression_clause","named":true},{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"modifier","named":true}]}},"accessor_list":{"type":"accessor_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"accessor_declaration","named":true}]}},"alias_qualified_name":{"type":"alias_qualified_name","named":true,"fields":{"alias":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"generic_name","named":true},{"type":"identifier","named":true}]}}},"and_pattern":{"type":"and_pattern","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true}]}}},"anonymous_method_expression":{"type":"anonymous_method_expression","named":true,"fields":{"parameters":{"multiple":false,"required":false,"types":[{"type":"parameter_list","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"block","named":true},{"type":"modifier","named":true}]}},"anonymous_object_creation_expression":{"type":"anonymous_object_creation_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"identifier","named":true}]}},"argument":{"type":"argument","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"declaration_expression","named":true},{"type":"expression","named":true}]}},"argument_list":{"type":"argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"argument","named":true}]}},"array_creation_expression":{"type":"array_creation_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"array_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"initializer_expression","named":true}]}},"array_rank_specifier":{"type":"array_rank_specifier","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}},"array_type":{"type":"array_type","named":true,"fields":{"rank":{"multiple":false,"required":true,"types":[{"type":"array_rank_specifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"array_type","named":true},{"type":"function_pointer_type","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"nullable_type","named":true},{"type":"pointer_type","named":true},{"type":"predefined_type","named":true},{"type":"qualified_name","named":true},{"type":"tuple_type","named":true}]}}},"arrow_expression_clause":{"type":"arrow_expression_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"as_expression":{"type":"as_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"assignment_expression":{"type":"assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"lvalue_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"attribute":{"type":"attribute","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"qualified_name","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"attribute_argument_list","named":true}]}},"attribute_argument":{"type":"attribute_argument","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"identifier","named":true}]}},"attribute_argument_list":{"type":"attribute_argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_argument","named":true}]}},"attribute_list":{"type":"attribute_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute","named":true},{"type":"attribute_target_specifier","named":true}]}},"attribute_target_specifier":{"type":"attribute_target_specifier","named":true,"fields":{}},"await_expression":{"type":"await_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"base_list":{"type":"base_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"argument_list","named":true},{"type":"primary_constructor_base_type","named":true},{"type":"type","named":true}]}},"binary_expression":{"type":"binary_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"boolean_literal","named":true},{"type":"character_literal","named":true},{"type":"expression","named":true},{"type":"identifier","named":true},{"type":"integer_literal","named":true},{"type":"parenthesized_expression","named":true},{"type":"unary_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"boolean_literal","named":true},{"type":"character_literal","named":true},{"type":"expression","named":true},{"type":"identifier","named":true},{"type":"integer_literal","named":true},{"type":"parenthesized_expression","named":true},{"type":"unary_expression","named":true}]}}},"block":{"type":"block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}},"boolean_literal":{"type":"boolean_literal","named":true,"fields":{}},"bracketed_argument_list":{"type":"bracketed_argument_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"argument","named":true}]}},"bracketed_parameter_list":{"type":"bracketed_parameter_list","named":true,"fields":{"name":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]},"type":{"multiple":true,"required":false,"types":[{"type":"array_type","named":true},{"type":"nullable_type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"parameter","named":true}]}},"break_statement":{"type":"break_statement","named":true,"fields":{}},"calling_convention":{"type":"calling_convention","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]}},"cast_expression":{"type":"cast_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"catch_clause":{"type":"catch_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"catch_declaration","named":true},{"type":"catch_filter_clause","named":true}]}},"catch_declaration":{"type":"catch_declaration","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"catch_filter_clause":{"type":"catch_filter_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"character_literal":{"type":"character_literal","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"character_literal_content","named":true},{"type":"escape_sequence","named":true}]}},"checked_expression":{"type":"checked_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"checked_statement":{"type":"checked_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"class_declaration":{"type":"class_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"base_list","named":true},{"type":"modifier","named":true},{"type":"parameter_list","named":true},{"type":"type_parameter_constraints_clause","named":true},{"type":"type_parameter_list","named":true}]}},"compilation_unit":{"type":"compilation_unit","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"extern_alias_directive","named":true},{"type":"file_scoped_namespace_declaration","named":true},{"type":"global_attribute","named":true},{"type":"global_statement","named":true},{"type":"namespace_declaration","named":true},{"type":"preproc_if","named":true},{"type":"shebang_directive","named":true},{"type":"type_declaration","named":true},{"type":"using_directive","named":true}]}},"conditional_access_expression":{"type":"conditional_access_expression","named":true,"fields":{"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"element_binding_expression","named":true},{"type":"member_binding_expression","named":true}]}},"conditional_expression":{"type":"conditional_expression","named":true,"fields":{"alternative":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"constant_pattern":{"type":"constant_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"cast_expression","named":true},{"type":"default_expression","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"interpolated_string_expression","named":true},{"type":"invocation_expression","named":true},{"type":"literal","named":true},{"type":"member_access_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"postfix_unary_expression","named":true},{"type":"prefix_unary_expression","named":true},{"type":"sizeof_expression","named":true},{"type":"tuple_expression","named":true},{"type":"typeof_expression","named":true}]}},"constructor_constraint":{"type":"constructor_constraint","named":true,"fields":{}},"constructor_declaration":{"type":"constructor_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"arrow_expression_clause","named":true},{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"constructor_initializer","named":true},{"type":"modifier","named":true}]}},"constructor_initializer":{"type":"constructor_initializer","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]}},"continue_statement":{"type":"continue_statement","named":true,"fields":{}},"conversion_operator_declaration":{"type":"conversion_operator_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"arrow_expression_clause","named":true},{"type":"block","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"explicit_interface_specifier","named":true},{"type":"modifier","named":true}]}},"declaration_expression":{"type":"declaration_expression","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"declaration_list":{"type":"declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true}]}},"declaration_pattern":{"type":"declaration_pattern","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"discard","named":true},{"type":"parenthesized_variable_designation","named":true}]}},"default_expression":{"type":"default_expression","named":true,"fields":{"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}}},"delegate_declaration":{"type":"delegate_declaration","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameter_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"modifier","named":true},{"type":"type_parameter_constraints_clause","named":true}]}},"destructor_declaration":{"type":"destructor_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"arrow_expression_clause","named":true},{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true}]}},"do_statement":{"type":"do_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"element_access_expression":{"type":"element_access_expression","named":true,"fields":{"expression":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"subscript":{"multiple":false,"required":true,"types":[{"type":"bracketed_argument_list","named":true}]}}},"element_binding_expression":{"type":"element_binding_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"argument","named":true}]}},"empty_statement":{"type":"empty_statement","named":true,"fields":{}},"enum_declaration":{"type":"enum_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"enum_member_declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"base_list","named":true},{"type":"modifier","named":true}]}},"enum_member_declaration":{"type":"enum_member_declaration","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true}]}},"enum_member_declaration_list":{"type":"enum_member_declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"enum_member_declaration","named":true},{"type":"preproc_if","named":true}]}},"event_declaration":{"type":"event_declaration","named":true,"fields":{"accessors":{"multiple":false,"required":false,"types":[{"type":"accessor_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"explicit_interface_specifier","named":true},{"type":"modifier","named":true}]}},"event_field_declaration":{"type":"event_field_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute_list","named":true},{"type":"modifier","named":true},{"type":"variable_declaration","named":true}]}},"explicit_interface_specifier":{"type":"explicit_interface_specifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"qualified_name","named":true}]}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"assignment_expression","named":true},{"type":"await_expression","named":true},{"type":"invocation_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"postfix_unary_expression","named":true},{"type":"prefix_unary_expression","named":true}]}},"extern_alias_directive":{"type":"extern_alias_directive","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}}},"field_declaration":{"type":"field_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute_list","named":true},{"type":"modifier","named":true},{"type":"variable_declaration","named":true}]}},"file_scoped_namespace_declaration":{"type":"file_scoped_namespace_declaration","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"qualified_name","named":true}]}}},"finally_clause":{"type":"finally_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"fixed_statement":{"type":"fixed_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"statement","named":true},{"type":"variable_declaration","named":true}]}},"for_statement":{"type":"for_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"initializer":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"variable_declaration","named":true}]},"update":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}}},"foreach_statement":{"type":"foreach_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"identifier","named":true},{"type":"tuple_pattern","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}}},"from_clause":{"type":"from_clause","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"function_pointer_parameter":{"type":"function_pointer_parameter","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"array_type","named":true},{"type":"function_pointer_type","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"implicit_type","named":true},{"type":"nullable_type","named":true},{"type":"pointer_type","named":true},{"type":"predefined_type","named":true},{"type":"qualified_name","named":true},{"type":"tuple_type","named":true}]}}},"function_pointer_type":{"type":"function_pointer_type","named":true,"fields":{"returns":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"calling_convention","named":true},{"type":"function_pointer_parameter","named":true}]}},"generic_name":{"type":"generic_name","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"type_argument_list","named":true}]}},"global_attribute":{"type":"global_attribute","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute","named":true}]}},"global_statement":{"type":"global_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}},"goto_statement":{"type":"goto_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"group_clause":{"type":"group_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"identifier":{"type":"identifier","named":true,"fields":{}},"if_statement":{"type":"if_statement","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}}},"implicit_array_creation_expression":{"type":"implicit_array_creation_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"initializer_expression","named":true}]}},"implicit_object_creation_expression":{"type":"implicit_object_creation_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"argument_list","named":true},{"type":"initializer_expression","named":true}]}},"implicit_parameter":{"type":"implicit_parameter","named":true,"fields":{}},"implicit_stackalloc_expression":{"type":"implicit_stackalloc_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"initializer_expression","named":true}]}},"implicit_type":{"type":"implicit_type","named":true,"fields":{}},"indexer_declaration":{"type":"indexer_declaration","named":true,"fields":{"accessors":{"multiple":false,"required":false,"types":[{"type":"accessor_list","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"bracketed_parameter_list","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"arrow_expression_clause","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"explicit_interface_specifier","named":true},{"type":"modifier","named":true}]}},"initializer_expression":{"type":"initializer_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}},"interface_declaration":{"type":"interface_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameter_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"base_list","named":true},{"type":"modifier","named":true},{"type":"type_parameter_constraints_clause","named":true}]}},"interpolated_string_expression":{"type":"interpolated_string_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"escape_sequence","named":true},{"type":"interpolation","named":true},{"type":"interpolation_quote","named":true},{"type":"interpolation_start","named":true},{"type":"string_content","named":true}]}},"interpolation":{"type":"interpolation","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"interpolation_alignment_clause","named":true},{"type":"interpolation_brace","named":true},{"type":"interpolation_format_clause","named":true}]}},"interpolation_alignment_clause":{"type":"interpolation_alignment_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"interpolation_format_clause":{"type":"interpolation_format_clause","named":true,"fields":{}},"invocation_expression":{"type":"invocation_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"is_expression":{"type":"is_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"is_pattern_expression":{"type":"is_pattern_expression","named":true,"fields":{"expression":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"pattern":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true}]}}},"join_clause":{"type":"join_clause","named":true,"fields":{"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"identifier","named":true},{"type":"join_into_clause","named":true}]}},"join_into_clause":{"type":"join_into_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"labeled_statement":{"type":"labeled_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"statement","named":true}]}},"lambda_expression":{"type":"lambda_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"expression","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"implicit_parameter","named":true},{"type":"parameter_list","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"modifier","named":true}]}},"let_clause":{"type":"let_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"identifier","named":true}]}},"list_pattern":{"type":"list_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"pattern","named":true}]}},"local_declaration_statement":{"type":"local_declaration_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"modifier","named":true},{"type":"variable_declaration","named":true}]}},"local_function_statement":{"type":"local_function_statement","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"arrow_expression_clause","named":true},{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameter_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"modifier","named":true},{"type":"type_parameter_constraints_clause","named":true}]}},"lock_statement":{"type":"lock_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"statement","named":true}]}},"makeref_expression":{"type":"makeref_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"member_access_expression":{"type":"member_access_expression","named":true,"fields":{"expression":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"expression","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"predefined_type","named":true},{"type":"qualified_name","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"generic_name","named":true},{"type":"identifier","named":true}]}}},"member_binding_expression":{"type":"member_binding_expression","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"generic_name","named":true},{"type":"identifier","named":true}]}}},"method_declaration":{"type":"method_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"arrow_expression_clause","named":true},{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"returns":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameter_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"explicit_interface_specifier","named":true},{"type":"modifier","named":true},{"type":"type_parameter_constraints_clause","named":true}]}},"modifier":{"type":"modifier","named":true,"fields":{}},"namespace_declaration":{"type":"namespace_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"qualified_name","named":true}]}}},"negated_pattern":{"type":"negated_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true}]}},"nullable_type":{"type":"nullable_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"array_type","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"predefined_type","named":true},{"type":"qualified_name","named":true},{"type":"tuple_type","named":true}]}}},"object_creation_expression":{"type":"object_creation_expression","named":true,"fields":{"arguments":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]},"initializer":{"multiple":false,"required":false,"types":[{"type":"initializer_expression","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"operator_declaration":{"type":"operator_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"arrow_expression_clause","named":true},{"type":"block","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"explicit_interface_specifier","named":true},{"type":"modifier","named":true}]}},"or_pattern":{"type":"or_pattern","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true}]}}},"order_by_clause":{"type":"order_by_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"parameter":{"type":"parameter","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"expression","named":true},{"type":"modifier","named":true}]}},"parameter_list":{"type":"parameter_list","named":true,"fields":{"name":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]},"type":{"multiple":true,"required":false,"types":[{"type":"array_type","named":true},{"type":"nullable_type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"parameter","named":true}]}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"boolean_literal","named":true},{"type":"character_literal","named":true},{"type":"integer_literal","named":true},{"type":"lvalue_expression","named":true},{"type":"non_lvalue_expression","named":true},{"type":"unary_expression","named":true}]}},"parenthesized_pattern":{"type":"parenthesized_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true}]}},"parenthesized_variable_designation":{"type":"parenthesized_variable_designation","named":true,"fields":{"name":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"discard","named":true},{"type":"parenthesized_variable_designation","named":true}]}},"pointer_type":{"type":"pointer_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"function_pointer_type","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"nullable_type","named":true},{"type":"pointer_type","named":true},{"type":"predefined_type","named":true},{"type":"qualified_name","named":true},{"type":"tuple_type","named":true}]}}},"positional_pattern_clause":{"type":"positional_pattern_clause","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"subpattern","named":true}]}},"postfix_unary_expression":{"type":"postfix_unary_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"prefix_unary_expression":{"type":"prefix_unary_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"preproc_define":{"type":"preproc_define","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"preproc_arg","named":true}]}},"preproc_elif":{"type":"preproc_elif","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_else","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"boolean_literal","named":true},{"type":"character_literal","named":true},{"type":"identifier","named":true},{"type":"integer_literal","named":true},{"type":"parenthesized_expression","named":true},{"type":"unary_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"enum_member_declaration","named":true},{"type":"expression","named":true},{"type":"extern_alias_directive","named":true},{"type":"file_scoped_namespace_declaration","named":true},{"type":"global_attribute","named":true},{"type":"statement","named":true},{"type":"type_declaration","named":true}]}},"preproc_else":{"type":"preproc_else","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"enum_member_declaration","named":true},{"type":"expression","named":true},{"type":"extern_alias_directive","named":true},{"type":"file_scoped_namespace_declaration","named":true},{"type":"global_attribute","named":true},{"type":"statement","named":true},{"type":"type_declaration","named":true}]}},"preproc_endregion":{"type":"preproc_endregion","named":true,"fields":{"content":{"multiple":false,"required":false,"types":[{"type":"preproc_arg","named":true}]}}},"preproc_error":{"type":"preproc_error","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"preproc_arg","named":true}]}},"preproc_if":{"type":"preproc_if","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_else","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"boolean_literal","named":true},{"type":"character_literal","named":true},{"type":"identifier","named":true},{"type":"integer_literal","named":true},{"type":"parenthesized_expression","named":true},{"type":"unary_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"enum_member_declaration","named":true},{"type":"expression","named":true},{"type":"extern_alias_directive","named":true},{"type":"file_scoped_namespace_declaration","named":true},{"type":"global_attribute","named":true},{"type":"statement","named":true},{"type":"type_declaration","named":true}]}},"preproc_line":{"type":"preproc_line","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"integer_literal","named":true},{"type":"string_literal","named":true}]}},"preproc_nullable":{"type":"preproc_nullable","named":true,"fields":{}},"preproc_pragma":{"type":"preproc_pragma","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true},{"type":"integer_literal","named":true},{"type":"string_literal","named":true}]}},"preproc_region":{"type":"preproc_region","named":true,"fields":{"content":{"multiple":false,"required":false,"types":[{"type":"preproc_arg","named":true}]}}},"preproc_undef":{"type":"preproc_undef","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"preproc_arg","named":true}]}},"preproc_warning":{"type":"preproc_warning","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"preproc_arg","named":true}]}},"primary_constructor_base_type":{"type":"primary_constructor_base_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"qualified_name","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]}},"property_declaration":{"type":"property_declaration","named":true,"fields":{"accessors":{"multiple":false,"required":false,"types":[{"type":"accessor_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"arrow_expression_clause","named":true},{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"explicit_interface_specifier","named":true},{"type":"modifier","named":true}]}},"property_pattern_clause":{"type":"property_pattern_clause","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"subpattern","named":true}]}},"qualified_name":{"type":"qualified_name","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"generic_name","named":true},{"type":"identifier","named":true}]},"qualifier":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"qualified_name","named":true}]}}},"query_expression":{"type":"query_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"from_clause","named":true},{"type":"group_clause","named":true},{"type":"identifier","named":true},{"type":"join_clause","named":true},{"type":"let_clause","named":true},{"type":"order_by_clause","named":true},{"type":"select_clause","named":true},{"type":"where_clause","named":true}]}},"range_expression":{"type":"range_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}},"raw_string_literal":{"type":"raw_string_literal","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"raw_string_content","named":true},{"type":"raw_string_end","named":true},{"type":"raw_string_start","named":true}]}},"record_declaration":{"type":"record_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"base_list","named":true},{"type":"modifier","named":true},{"type":"parameter_list","named":true},{"type":"type_parameter_constraints_clause","named":true},{"type":"type_parameter_list","named":true}]}},"recursive_pattern":{"type":"recursive_pattern","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"discard","named":true},{"type":"parenthesized_variable_designation","named":true},{"type":"positional_pattern_clause","named":true},{"type":"property_pattern_clause","named":true}]}},"ref_expression":{"type":"ref_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"ref_type":{"type":"ref_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"reftype_expression":{"type":"reftype_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"refvalue_expression":{"type":"refvalue_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"relational_pattern":{"type":"relational_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"return_statement":{"type":"return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"scoped_type":{"type":"scoped_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"alias_qualified_name","named":true},{"type":"generic_name","named":true},{"type":"identifier","named":true},{"type":"qualified_name","named":true},{"type":"ref_type","named":true}]}}},"select_clause":{"type":"select_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"sizeof_expression":{"type":"sizeof_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"stackalloc_expression":{"type":"stackalloc_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"array_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"initializer_expression","named":true}]}},"string_literal":{"type":"string_literal","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"string_literal_content","named":true},{"type":"string_literal_encoding","named":true}]}},"string_literal_content":{"type":"string_literal_content","named":true,"fields":{}},"struct_declaration":{"type":"struct_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true},{"type":"base_list","named":true},{"type":"modifier","named":true},{"type":"parameter_list","named":true},{"type":"type_parameter_constraints_clause","named":true},{"type":"type_parameter_list","named":true}]}},"subpattern":{"type":"subpattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"pattern","named":true}]}},"switch_body":{"type":"switch_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"switch_section","named":true}]}},"switch_expression":{"type":"switch_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"switch_expression_arm","named":true}]}},"switch_expression_arm":{"type":"switch_expression_arm","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"pattern","named":true},{"type":"when_clause","named":true}]}},"switch_section":{"type":"switch_section","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"pattern","named":true},{"type":"statement","named":true},{"type":"when_clause","named":true}]}},"switch_statement":{"type":"switch_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"switch_body","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"tuple_expression","named":true}]}}},"throw_expression":{"type":"throw_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"throw_statement":{"type":"throw_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"try_statement":{"type":"try_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"catch_clause","named":true},{"type":"finally_clause","named":true}]}},"tuple_element":{"type":"tuple_element","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"tuple_expression":{"type":"tuple_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"argument","named":true}]}},"tuple_pattern":{"type":"tuple_pattern","named":true,"fields":{"name":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"discard","named":true},{"type":"tuple_pattern","named":true}]}},"tuple_type":{"type":"tuple_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"tuple_element","named":true}]}},"type_argument_list":{"type":"type_argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"type","named":true}]}},"type_parameter":{"type":"type_parameter","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_list","named":true}]}},"type_parameter_constraint":{"type":"type_parameter_constraint","named":true,"fields":{"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"constructor_constraint","named":true}]}},"type_parameter_constraints_clause":{"type":"type_parameter_constraints_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"type_parameter_constraint","named":true}]}},"type_parameter_list":{"type":"type_parameter_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type_parameter","named":true}]}},"type_pattern":{"type":"type_pattern","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"typeof_expression":{"type":"typeof_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"unary_expression":{"type":"unary_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"boolean_literal","named":true},{"type":"character_literal","named":true},{"type":"identifier","named":true},{"type":"integer_literal","named":true},{"type":"parenthesized_expression","named":true},{"type":"unary_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"unsafe_statement":{"type":"unsafe_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"using_directive":{"type":"using_directive","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"using_statement":{"type":"using_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"variable_declaration","named":true}]}},"var_pattern":{"type":"var_pattern","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"discard","named":true},{"type":"parenthesized_variable_designation","named":true}]}},"variable_declaration":{"type":"variable_declaration","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"variable_declarator","named":true}]}},"variable_declarator":{"type":"variable_declarator","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"bracketed_argument_list","named":true},{"type":"expression","named":true},{"type":"tuple_pattern","named":true}]}},"when_clause":{"type":"when_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"where_clause":{"type":"where_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"while_statement":{"type":"while_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"with_expression":{"type":"with_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"with_initializer","named":true}]}},"with_initializer":{"type":"with_initializer","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"identifier","named":true}]}},"yield_statement":{"type":"yield_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"character_literal_content":{"type":"character_literal_content","named":true},"comment":{"type":"comment","named":true},"discard":{"type":"discard","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"integer_literal":{"type":"integer_literal","named":true},"interpolation_brace":{"type":"interpolation_brace","named":true},"interpolation_quote":{"type":"interpolation_quote","named":true},"interpolation_start":{"type":"interpolation_start","named":true},"null_literal":{"type":"null_literal","named":true},"predefined_type":{"type":"predefined_type","named":true},"preproc_arg":{"type":"preproc_arg","named":true},"raw_string_content":{"type":"raw_string_content","named":true},"raw_string_end":{"type":"raw_string_end","named":true},"raw_string_start":{"type":"raw_string_start","named":true},"real_literal":{"type":"real_literal","named":true},"shebang_directive":{"type":"shebang_directive","named":true},"string_content":{"type":"string_content","named":true},"string_literal_encoding":{"type":"string_literal_encoding","named":true},"verbatim_string_literal":{"type":"verbatim_string_literal","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = c_sharpTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "attribute_target_specifier"
  | "boolean_literal"
  | "break_statement"
  | "constructor_constraint"
  | "continue_statement"
  | "empty_statement"
  | "identifier"
  | "implicit_parameter"
  | "implicit_type"
  | "interpolation_format_clause"
  | "modifier"
  | "preproc_nullable"
  | "string_literal_content"
  | "character_literal_content"
  | "comment"
  | "discard"
  | "escape_sequence"
  | "integer_literal"
  | "interpolation_brace"
  | "interpolation_quote"
  | "interpolation_start"
  | "null_literal"
  | "predefined_type"
  | "preproc_arg"
  | "raw_string_content"
  | "raw_string_end"
  | "raw_string_start"
  | "real_literal"
  | "shebang_directive"
  | "string_content"
  | "string_literal_encoding"
  | "verbatim_string_literal"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `declaration`: `class_declaration`, `constructor_declaration`, `conversion_operator_declaration`, `delegate_declaration`, `destructor_declaration`, `enum_declaration`, … */
  export type Declaration =
    | "class_declaration"
    | "constructor_declaration"
    | "conversion_operator_declaration"
    | "delegate_declaration"
    | "destructor_declaration"
    | "enum_declaration"
    | "event_declaration"
    | "event_field_declaration"
    | "field_declaration"
    | "indexer_declaration"
    | "interface_declaration"
    | "method_declaration"
    | "namespace_declaration"
    | "operator_declaration"
    | "preproc_if"
    | "property_declaration"
    | "record_declaration"
    | "struct_declaration"
    | "using_directive";
  /** `expression`: `element_access_expression`, `element_binding_expression`, `generic_name`, `identifier`, `member_access_expression`, `parenthesized_expression`, … */
  export type Expression = Kind.LvalueExpression | Kind.NonLvalueExpression;
  /** `literal`: `boolean_literal`, `character_literal`, `integer_literal`, `null_literal`, `raw_string_literal`, `real_literal`, … */
  export type Literal =
    | "boolean_literal"
    | "character_literal"
    | "integer_literal"
    | "null_literal"
    | "raw_string_literal"
    | "real_literal"
    | "string_literal"
    | "verbatim_string_literal";
  /** `lvalue_expression`: `element_access_expression`, `element_binding_expression`, `generic_name`, `identifier`, `member_access_expression`, `parenthesized_expression`, … */
  export type LvalueExpression =
    | "element_access_expression"
    | "element_binding_expression"
    | "generic_name"
    | "identifier"
    | "member_access_expression"
    | "parenthesized_expression"
    | "prefix_unary_expression"
    | "tuple_expression";
  /** `non_lvalue_expression`: `anonymous_method_expression`, `anonymous_object_creation_expression`, `array_creation_expression`, `as_expression`, `assignment_expression`, `await_expression`, … */
  export type NonLvalueExpression =
    | "anonymous_method_expression"
    | "anonymous_object_creation_expression"
    | "array_creation_expression"
    | "as_expression"
    | "assignment_expression"
    | "await_expression"
    | "binary_expression"
    | "cast_expression"
    | "checked_expression"
    | "conditional_access_expression"
    | "conditional_expression"
    | "default_expression"
    | "implicit_array_creation_expression"
    | "implicit_object_creation_expression"
    | "implicit_stackalloc_expression"
    | "initializer_expression"
    | "interpolated_string_expression"
    | "invocation_expression"
    | "is_expression"
    | "is_pattern_expression"
    | "lambda_expression"
    | Kind.Literal
    | "makeref_expression"
    | "object_creation_expression"
    | "parenthesized_expression"
    | "postfix_unary_expression"
    | "prefix_unary_expression"
    | "preproc_if"
    | "query_expression"
    | "range_expression"
    | "ref_expression"
    | "reftype_expression"
    | "refvalue_expression"
    | "sizeof_expression"
    | "stackalloc_expression"
    | "switch_expression"
    | "throw_expression"
    | "typeof_expression"
    | "with_expression";
  /** `pattern`: `and_pattern`, `constant_pattern`, `declaration_pattern`, `discard`, `list_pattern`, `negated_pattern`, … */
  export type Pattern =
    | "and_pattern"
    | "constant_pattern"
    | "declaration_pattern"
    | "discard"
    | "list_pattern"
    | "negated_pattern"
    | "or_pattern"
    | "parenthesized_pattern"
    | "recursive_pattern"
    | "relational_pattern"
    | "type_pattern"
    | "var_pattern";
  /** `statement`: `block`, `break_statement`, `checked_statement`, `continue_statement`, `do_statement`, `empty_statement`, … */
  export type Statement =
    | "block"
    | "break_statement"
    | "checked_statement"
    | "continue_statement"
    | "do_statement"
    | "empty_statement"
    | "expression_statement"
    | "fixed_statement"
    | "for_statement"
    | "foreach_statement"
    | "goto_statement"
    | "if_statement"
    | "labeled_statement"
    | "local_declaration_statement"
    | "local_function_statement"
    | "lock_statement"
    | "preproc_if"
    | "return_statement"
    | "switch_statement"
    | "throw_statement"
    | "try_statement"
    | "unsafe_statement"
    | "using_statement"
    | "while_statement"
    | "yield_statement";
  /** `type`: `alias_qualified_name`, `array_type`, `function_pointer_type`, `generic_name`, `identifier`, `implicit_type`, … */
  export type Type =
    | "alias_qualified_name"
    | "array_type"
    | "function_pointer_type"
    | "generic_name"
    | "identifier"
    | "implicit_type"
    | "nullable_type"
    | "pointer_type"
    | "predefined_type"
    | "qualified_name"
    | "ref_type"
    | "scoped_type"
    | "tuple_type";
  /** `type_declaration`: `class_declaration`, `delegate_declaration`, `enum_declaration`, `interface_declaration`, `record_declaration`, `struct_declaration` */
  export type TypeDeclaration =
    | "class_declaration"
    | "delegate_declaration"
    | "enum_declaration"
    | "interface_declaration"
    | "record_declaration"
    | "struct_declaration";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.accessorDeclaration()`: a `accessor_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹name› (‹body› | ‹body› ; | ;)
   * ```
   */
  export interface AccessorDeclaration {
    /** One of `arrow_expression_clause`, `block`. Leave it out for an empty `block`. */
    body?: Child<"arrow_expression_clause" | "block">;
    /** `identifier`, or `add`, `get`, `init`, `remove`, `set` */
    name: Child<"identifier"> | Leaf | string | "add" | "get" | "init" | "remove" | "set";
    /** The children, in order. Each is one of `attribute_list`, `modifier` */
    children?: (Child<"attribute_list" | "modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.accessorList()`: a `accessor_list`.
   *
   * ```text
   * { [accessor_declaration…] }
   * ```
   */
  export interface AccessorList {
    /** The children, in order. Each is `accessor_declaration` */
    children?: Child<"accessor_declaration">[];
  }
  /**
   * The input of `b.aliasQualifiedName()`: a `alias_qualified_name`.
   *
   * ```text
   * ‹alias› :: ‹name›
   * ```
   */
  export interface AliasQualifiedName {
    /** `identifier` */
    alias: Child<"identifier"> | Leaf | string;
    /** One of `generic_name`, `identifier` */
    name: Child<"generic_name" | "identifier"> | Leaf | string;
  }
  /**
   * The input of `b.andPattern()`: a `and_pattern`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface AndPattern {
    /** `pattern` */
    left: Child<Kind.Pattern> | Leaf | string;
    /** `and` */
    operator: "and";
    /** `pattern` */
    right: Child<Kind.Pattern> | Leaf | string;
  }
  /**
   * The input of `b.anonymousMethodExpression()`: a `anonymous_method_expression`.
   *
   * ```text
   * [modifier…] delegate [‹parameters›] block
   * ```
   */
  export interface AnonymousMethodExpression {
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** The children, in order. Each is one of `block`, `modifier` */
    children?: (Child<"block" | "modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.anonymousObjectCreationExpression()`: a `anonymous_object_creation_expression`.
   *
   * ```text
   * new { [(identifier = expression | expression) [, (identifier = expression | expression)…]] [,] }
   * ```
   */
  export interface AnonymousObjectCreationExpression {
    /** The children, in order. Each is one of `expression`, `identifier` */
    children?: (Child<Kind.Expression | "identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.argument()`: a `argument`.
   *
   * ```text
   * [‹name› :] [ref | out | in] (expression | declaration_expression)
   * ```
   */
  export interface Argument {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `declaration_expression`, `expression` */
    children: (Child<"declaration_expression" | Kind.Expression> | Leaf | string)[];
    /** Prints the `in` keyword. */
    in?: boolean;
    /** Prints the `out` keyword. */
    out?: boolean;
    /** Prints the `ref` keyword. */
    ref?: boolean;
  }
  /**
   * The input of `b.argumentList()`: a `argument_list`.
   *
   * ```text
   * ( [argument [, argument…]] )
   * ```
   */
  export interface ArgumentList {
    /** The children, in order. Each is `argument` */
    children?: Child<"argument">[];
  }
  /**
   * The input of `b.arrayCreationExpression()`: a `array_creation_expression`.
   *
   * ```text
   * new ‹type› [initializer_expression]
   * ```
   */
  export interface ArrayCreationExpression {
    /** `array_type` */
    type: Child<"array_type">;
    /** The children, in order. Each is `initializer_expression` */
    children?: Child<"initializer_expression">[];
  }
  /**
   * The input of `b.arrayRankSpecifier()`: a `array_rank_specifier`.
   *
   * ```text
   * [ [[expression] [, [expression]…]] ]
   * ```
   */
  export interface ArrayRankSpecifier {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.arrayType()`: a `array_type`.
   *
   * ```text
   * ‹type› ‹rank›
   * ```
   */
  export interface ArrayType {
    /** `array_rank_specifier`. Leave it out for an empty `array_rank_specifier`. */
    rank?: Child<"array_rank_specifier">;
    /** One of `alias_qualified_name`, `array_type`, `function_pointer_type`, `generic_name`, `identifier`, `nullable_type`, … */
    type:
      | Child<
          | "alias_qualified_name"
          | "array_type"
          | "function_pointer_type"
          | "generic_name"
          | "identifier"
          | "nullable_type"
          | "pointer_type"
          | "predefined_type"
          | "qualified_name"
          | "tuple_type"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.arrowExpressionClause()`: a `arrow_expression_clause`.
   *
   * ```text
   * => expression
   * ```
   */
  export interface ArrowExpressionClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.asExpression()`: a `as_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface AsExpression {
    /** `expression` */
    left: Child<Kind.Expression> | Leaf | string;
    /** `as` */
    operator: "as";
    /** `type` */
    right: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.assignmentExpression()`: a `assignment_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface AssignmentExpression {
    /** `lvalue_expression` */
    left: Child<Kind.LvalueExpression> | Leaf | string;
    /** `%=`, `&=`, `*=`, `+=`, `-=`, `/=`, … */
    operator:
      | "%="
      | "&="
      | "*="
      | "+="
      | "-="
      | "/="
      | "<<="
      | "="
      | ">>="
      | ">>>="
      | "??="
      | "^="
      | "|=";
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.attribute()`: a `attribute`.
   *
   * ```text
   * ‹name› [attribute_argument_list]
   * ```
   */
  export interface Attribute {
    /** One of `alias_qualified_name`, `generic_name`, `identifier`, `qualified_name` */
    name:
      | Child<"alias_qualified_name" | "generic_name" | "identifier" | "qualified_name">
      | Leaf
      | string;
    /** The children, in order. Each is `attribute_argument_list` */
    children?: Child<"attribute_argument_list">[];
  }
  /**
   * The input of `b.attributeArgument()`: a `attribute_argument`.
   *
   * ```text
   * [identifier (: | =)] expression
   * ```
   */
  export interface AttributeArgument {
    /** The children, in order. Each is one of `expression`, `identifier` */
    children: (Child<Kind.Expression | "identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.attributeArgumentList()`: a `attribute_argument_list`.
   *
   * ```text
   * ( [attribute_argument [, attribute_argument…]] )
   * ```
   */
  export interface AttributeArgumentList {
    /** The children, in order. Each is `attribute_argument` */
    children?: Child<"attribute_argument">[];
  }
  /**
   * The input of `b.attributeList()`: a `attribute_list`.
   *
   * ```text
   * [ [attribute_target_specifier] attribute [, attribute…] [,] ]
   * ```
   */
  export interface AttributeList {
    /** The children, in order. Each is one of `attribute`, `attribute_target_specifier` */
    children: (Child<"attribute" | "attribute_target_specifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.awaitExpression()`: a `await_expression`.
   *
   * ```text
   * await expression
   * ```
   */
  export interface AwaitExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.baseList()`: a `base_list`.
   *
   * ```text
   * : type [argument_list] [, type [argument_list]…]
   * ```
   */
  export interface BaseList {
    /** The children, in order. Each is one of `argument_list`, `primary_constructor_base_type`, `type` */
    children?: (
      | Child<"argument_list" | "primary_constructor_base_type" | Kind.Type>
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.binaryExpression()`: a `binary_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface BinaryExpression {
    /** One of `binary_expression`, `boolean_literal`, `character_literal`, `expression`, `identifier`, `integer_literal`, … */
    left:
      | Child<
          | "binary_expression"
          | "boolean_literal"
          | "character_literal"
          | Kind.Expression
          | "identifier"
          | "integer_literal"
          | "parenthesized_expression"
          | Kind.LvalueExpression
          | Kind.NonLvalueExpression
          | "unary_expression"
        >
      | Leaf
      | string;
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
      | ">>>"
      | "??"
      | "^"
      | "|"
      | "||";
    /** One of `binary_expression`, `boolean_literal`, `character_literal`, `expression`, `identifier`, `integer_literal`, … */
    right:
      | Child<
          | "binary_expression"
          | "boolean_literal"
          | "character_literal"
          | Kind.Expression
          | "identifier"
          | "integer_literal"
          | "parenthesized_expression"
          | Kind.LvalueExpression
          | Kind.NonLvalueExpression
          | "unary_expression"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.block()`: a `block`.
   *
   * ```text
   * { [statement…] }
   * ```
   */
  export interface Block {
    /** The children, in order. Each is `statement` */
    children?: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.bracketedArgumentList()`: a `bracketed_argument_list`.
   *
   * ```text
   * [ argument [, argument…] [,] ]
   * ```
   */
  export interface BracketedArgumentList {
    /** The children, in order. Each is `argument` */
    children: Child<"argument">[];
  }
  /**
   * The input of `b.bracketedParameterList()`: a `bracketed_parameter_list`.
   *
   * ```text
   * [ [(parameter | [attribute_list…] params ‹type› ‹name›) [, (parameter | [attribute_list…] params ‹type› ‹name›)…]] ]
   * ```
   */
  export interface BracketedParameterList {
    /** `identifier` */
    name?: Many<Child<"identifier"> | Leaf | string>;
    /** One of `array_type`, `nullable_type` */
    type?: Many<Child<"array_type" | "nullable_type">>;
    /** The children, in order. Each is one of `attribute_list`, `parameter` */
    children?: Child<"attribute_list" | "parameter">[];
  }
  /**
   * The input of `b.callingConvention()`: a `calling_convention`.
   *
   * ```text
   * (managed | unmanaged [[ (Cdecl | Stdcall | Thiscall | Fastcall | identifier) [, (Cdecl | Stdcall | Thiscall | Fastcall | identifier)…] ]])
   * ```
   */
  export interface CallingConvention {
    /** The children, in order. Each is `identifier` */
    children?: (Child<"identifier"> | Leaf | string)[];
    /** Prints the `Cdecl` keyword. */
    Cdecl?: boolean;
    /** Prints the `Fastcall` keyword. */
    Fastcall?: boolean;
    /** Prints the `Stdcall` keyword. */
    Stdcall?: boolean;
    /** Prints the `Thiscall` keyword. */
    Thiscall?: boolean;
    /** Prints the `managed` keyword. */
    managed?: boolean;
    /** Prints the `unmanaged` keyword. */
    unmanaged?: boolean;
  }
  /**
   * The input of `b.castExpression()`: a `cast_expression`.
   *
   * ```text
   * ( ‹type› ) ‹value›
   * ```
   */
  export interface CastExpression {
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.catchClause()`: a `catch_clause`.
   *
   * ```text
   * catch [catch_declaration] [catch_filter_clause] ‹body›
   * ```
   */
  export interface CatchClause {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** The children, in order. Each is one of `catch_declaration`, `catch_filter_clause` */
    children?: Child<"catch_declaration" | "catch_filter_clause">[];
  }
  /**
   * The input of `b.catchDeclaration()`: a `catch_declaration`.
   *
   * ```text
   * ( ‹type› [‹name›] )
   * ```
   */
  export interface CatchDeclaration {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.catchFilterClause()`: a `catch_filter_clause`.
   *
   * ```text
   * when ( expression )
   * ```
   */
  export interface CatchFilterClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.characterLiteral()`: a `character_literal`.
   *
   * ```text
   * ' (character_literal_content | escape_sequence) '
   * ```
   */
  export interface CharacterLiteral {
    /** The children, in order. Each is one of `character_literal_content`, `escape_sequence` */
    children: (Child<"character_literal_content" | "escape_sequence"> | Leaf | string)[];
  }
  /**
   * The input of `b.checkedExpression()`: a `checked_expression`.
   *
   * ```text
   * (checked | unchecked) ( expression )
   * ```
   */
  export interface CheckedExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `checked` keyword. */
    checked?: boolean;
    /** Prints the `unchecked` keyword. */
    unchecked?: boolean;
  }
  /**
   * The input of `b.checkedStatement()`: a `checked_statement`.
   *
   * ```text
   * (checked | unchecked) block
   * ```
   */
  export interface CheckedStatement {
    /** The children, in order. Each is `block` */
    children?: Child<"block">[];
    /** Prints the `checked` keyword. */
    checked?: boolean;
    /** Prints the `unchecked` keyword. */
    unchecked?: boolean;
  }
  /**
   * The input of `b.classDeclaration()`: a `class_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] class ‹name› [type_parameter_list] [parameter_list] [base_list] [type_parameter_constraints_clause…] ‹body›
   * ```
   */
  export interface ClassDeclaration {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `base_list`, `modifier`, `parameter_list`, `type_parameter_constraints_clause`, `type_parameter_list` */
    children?: (
      | Child<
          | "attribute_list"
          | "base_list"
          | "modifier"
          | "parameter_list"
          | "type_parameter_constraints_clause"
          | "type_parameter_list"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.compilationUnit()`: a `compilation_unit`.
   *
   * ```text
   * [shebang_directive] [((extern_alias_directive | using_directive | global_attribute | preproc_if | (namespace_declaration | type_declaration…
   * ```
   */
  export interface CompilationUnit {
    /** The children, in order. Each is one of `extern_alias_directive`, `file_scoped_namespace_declaration`, `global_attribute`, `global_statement`, `namespace_declaration`, `preproc_if`, … */
    children?: (
      | Child<
          | "extern_alias_directive"
          | "file_scoped_namespace_declaration"
          | "global_attribute"
          | "global_statement"
          | "namespace_declaration"
          | "preproc_if"
          | "shebang_directive"
          | Kind.TypeDeclaration
          | "using_directive"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.conditionalAccessExpression()`: a `conditional_access_expression`.
   *
   * ```text
   * ‹condition› ? (member_binding_expression | element_binding_expression)
   * ```
   */
  export interface ConditionalAccessExpression {
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `element_binding_expression`, `member_binding_expression` */
    children: Child<"element_binding_expression" | "member_binding_expression">[];
  }
  /**
   * The input of `b.conditionalExpression()`: a `conditional_expression`.
   *
   * ```text
   * ‹condition› ? ‹consequence› : ‹alternative›
   * ```
   */
  export interface ConditionalExpression {
    /** `expression` */
    alternative: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    consequence: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.constantPattern()`: a `constant_pattern`.
   *
   * ```text
   * (binary_expression | default_expression | interpolated_string_expression | parenthesized_expression | postfix_unary_expression | prefix_una…
   * ```
   */
  export interface ConstantPattern {
    /** The children, in order. Each is one of `binary_expression`, `cast_expression`, `default_expression`, `generic_name`, `identifier`, `interpolated_string_expression`, … */
    children: (
      | Child<
          | "binary_expression"
          | "cast_expression"
          | "default_expression"
          | "generic_name"
          | "identifier"
          | "interpolated_string_expression"
          | "invocation_expression"
          | Kind.Literal
          | "member_access_expression"
          | "parenthesized_expression"
          | "boolean_literal"
          | "character_literal"
          | "integer_literal"
          | Kind.LvalueExpression
          | Kind.NonLvalueExpression
          | "unary_expression"
          | "postfix_unary_expression"
          | "prefix_unary_expression"
          | "sizeof_expression"
          | "tuple_expression"
          | "typeof_expression"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.constructorDeclaration()`: a `constructor_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹name› ‹parameters› [constructor_initializer] (‹body› | ‹body› ; | ;)
   * ```
   */
  export interface ConstructorDeclaration {
    /** One of `arrow_expression_clause`, `block`. Leave it out for an empty `block`. */
    body?: Child<"arrow_expression_clause" | "block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** The children, in order. Each is one of `attribute_list`, `constructor_initializer`, `modifier` */
    children?: (Child<"attribute_list" | "constructor_initializer" | "modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.constructorInitializer()`: a `constructor_initializer`.
   *
   * ```text
   * : (base | this) argument_list
   * ```
   */
  export interface ConstructorInitializer {
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
    /** Prints the `base` keyword. */
    base?: boolean;
    /** Prints the `this` keyword. */
    this?: boolean;
  }
  /**
   * The input of `b.conversionOperatorDeclaration()`: a `conversion_operator_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] (implicit | explicit) [explicit_interface_specifier] operator [checked] ‹type› ‹parameters› (‹body› | ‹body› …
   * ```
   */
  export interface ConversionOperatorDeclaration {
    /** One of `arrow_expression_clause`, `block`. Leave it out for an empty `block`. */
    body?: Child<"arrow_expression_clause" | "block">;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `explicit_interface_specifier`, `modifier` */
    children?: (
      | Child<"attribute_list" | "explicit_interface_specifier" | "modifier">
      | Leaf
      | string
    )[];
    /** Prints the `checked` keyword. */
    checked?: boolean;
    /** Prints the `explicit` keyword. */
    explicit?: boolean;
    /** Prints the `implicit` keyword. */
    implicit?: boolean;
  }
  /**
   * The input of `b.declarationExpression()`: a `declaration_expression`.
   *
   * ```text
   * ‹type› ‹name›
   * ```
   */
  export interface DeclarationExpression {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.declarationList()`: a `declaration_list`.
   *
   * ```text
   * { [declaration…] }
   * ```
   */
  export interface DeclarationList {
    /** The children, in order. Each is `declaration` */
    children?: Child<Kind.Declaration>[];
  }
  /**
   * The input of `b.declarationPattern()`: a `declaration_pattern`.
   *
   * ```text
   * ‹type› (discard | parenthesized_variable_designation | ‹name›)
   * ```
   */
  export interface DeclarationPattern {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `discard`, `parenthesized_variable_designation`, `identifier` */
    children?: (
      | Child<"discard" | "parenthesized_variable_designation" | "identifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.defaultExpression()`: a `default_expression`.
   *
   * ```text
   * default [ ‹type› ]
   * ```
   */
  export interface DefaultExpression {
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.delegateDeclaration()`: a `delegate_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] delegate ‹type› ‹name› [‹typeParameters›] ‹parameters› [type_parameter_constraints_clause…] ;
   * ```
   */
  export interface DelegateDeclaration {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `type_parameter_list` */
    typeParameters?: Child<"type_parameter_list">;
    /** The children, in order. Each is one of `attribute_list`, `modifier`, `type_parameter_constraints_clause` */
    children?: (
      | Child<"attribute_list" | "modifier" | "type_parameter_constraints_clause">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.destructorDeclaration()`: a `destructor_declaration`.
   *
   * ```text
   * [attribute_list…] [extern] ~ ‹name› ‹parameters› (‹body› | ‹body› ; | ;)
   * ```
   */
  export interface DestructorDeclaration {
    /** One of `arrow_expression_clause`, `block`. Leave it out for an empty `block`. */
    body?: Child<"arrow_expression_clause" | "block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** The children, in order. Each is `attribute_list` */
    children?: Child<"attribute_list">[];
    /** Prints the `extern` keyword. */
    extern?: boolean;
  }
  /**
   * The input of `b.doStatement()`: a `do_statement`.
   *
   * ```text
   * do ‹body› while ( ‹condition› ) ;
   * ```
   */
  export interface DoStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.elementAccessExpression()`: a `element_access_expression`.
   *
   * ```text
   * ‹expression› ‹subscript›
   * ```
   */
  export interface ElementAccessExpression {
    /** `expression` */
    expression: Child<Kind.Expression> | Leaf | string;
    /** `bracketed_argument_list` */
    subscript: Child<"bracketed_argument_list">;
  }
  /**
   * The input of `b.elementBindingExpression()`: a `element_binding_expression`.
   *
   * ```text
   * bracketed_argument_list
   * ```
   */
  export interface ElementBindingExpression {
    /** The children, in order. Each is `argument` */
    children: Child<"argument">[];
  }
  /**
   * The input of `b.enumDeclaration()`: a `enum_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] enum ‹name› [base_list] ‹body›
   * ```
   */
  export interface EnumDeclaration {
    /** `enum_member_declaration_list`. Leave it out for an empty `enum_member_declaration_list`. */
    body?: Child<"enum_member_declaration_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `base_list`, `modifier` */
    children?: (Child<"attribute_list" | "base_list" | "modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.enumMemberDeclaration()`: a `enum_member_declaration`.
   *
   * ```text
   * [attribute_list…] ‹name› [= ‹value›]
   * ```
   */
  export interface EnumMemberDeclaration {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `attribute_list` */
    children?: Child<"attribute_list">[];
  }
  /**
   * The input of `b.enumMemberDeclarationList()`: a `enum_member_declaration_list`.
   *
   * ```text
   * { [(enum_member_declaration | preproc_if) [, (enum_member_declaration | preproc_if)…]] [,] }
   * ```
   */
  export interface EnumMemberDeclarationList {
    /** The children, in order. Each is one of `enum_member_declaration`, `preproc_if` */
    children?: Child<"enum_member_declaration" | "preproc_if">[];
  }
  /**
   * The input of `b.eventDeclaration()`: a `event_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] event ‹type› [explicit_interface_specifier] ‹name› (‹accessors› | ;)
   * ```
   */
  export interface EventDeclaration {
    /** `accessor_list`. Leave it out for an empty `accessor_list`. */
    accessors?: Child<"accessor_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `explicit_interface_specifier`, `modifier` */
    children?: (
      | Child<"attribute_list" | "explicit_interface_specifier" | "modifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.eventFieldDeclaration()`: a `event_field_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] event variable_declaration ;
   * ```
   */
  export interface EventFieldDeclaration {
    /** The children, in order. Each is one of `attribute_list`, `modifier`, `variable_declaration` */
    children: (Child<"attribute_list" | "modifier" | "variable_declaration"> | Leaf | string)[];
  }
  /**
   * The input of `b.explicitInterfaceSpecifier()`: a `explicit_interface_specifier`.
   *
   * ```text
   * (alias_qualified_name | qualified_name | (identifier | generic_name)) .
   * ```
   */
  export interface ExplicitInterfaceSpecifier {
    /** The children, in order. Each is one of `alias_qualified_name`, `generic_name`, `identifier`, `qualified_name` */
    children: (
      | Child<"alias_qualified_name" | "generic_name" | "identifier" | "qualified_name">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.expressionStatement()`: a `expression_statement`.
   *
   * ```text
   * (assignment_expression | invocation_expression | postfix_unary_expression | prefix_unary_expression | await_expression | object_creation_ex…
   * ```
   */
  export interface ExpressionStatement {
    /** The children, in order. Each is one of `assignment_expression`, `await_expression`, `invocation_expression`, `object_creation_expression`, `parenthesized_expression`, `boolean_literal`, … */
    children: (
      | Child<
          | "assignment_expression"
          | "await_expression"
          | "invocation_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | "boolean_literal"
          | "character_literal"
          | "integer_literal"
          | Kind.LvalueExpression
          | Kind.NonLvalueExpression
          | "unary_expression"
          | "postfix_unary_expression"
          | "prefix_unary_expression"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.externAliasDirective()`: a `extern_alias_directive`.
   *
   * ```text
   * extern alias ‹name› ;
   * ```
   */
  export interface ExternAliasDirective {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
  }
  /**
   * The input of `b.fieldDeclaration()`: a `field_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] variable_declaration ;
   * ```
   */
  export interface FieldDeclaration {
    /** The children, in order. Each is one of `attribute_list`, `modifier`, `variable_declaration` */
    children: (Child<"attribute_list" | "modifier" | "variable_declaration"> | Leaf | string)[];
  }
  /**
   * The input of `b.fileScopedNamespaceDeclaration()`: a `file_scoped_namespace_declaration`.
   *
   * ```text
   * namespace ‹name› ;
   * ```
   */
  export interface FileScopedNamespaceDeclaration {
    /** One of `alias_qualified_name`, `generic_name`, `identifier`, `qualified_name` */
    name:
      | Child<"alias_qualified_name" | "generic_name" | "identifier" | "qualified_name">
      | Leaf
      | string;
  }
  /**
   * The input of `b.finallyClause()`: a `finally_clause`.
   *
   * ```text
   * finally block
   * ```
   */
  export interface FinallyClause {
    /** The children, in order. Each is `block` */
    children?: Child<"block">[];
  }
  /**
   * The input of `b.fixedStatement()`: a `fixed_statement`.
   *
   * ```text
   * fixed ( variable_declaration ) statement
   * ```
   */
  export interface FixedStatement {
    /** The children, in order. Each is one of `statement`, `variable_declaration` */
    children: (Child<Kind.Statement | "variable_declaration"> | Leaf | string)[];
  }
  /**
   * The input of `b.forStatement()`: a `for_statement`.
   *
   * ```text
   * for ( [‹initializer›] ; [‹condition›] ; [‹update›] ) ‹body›
   * ```
   */
  export interface ForStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `expression` */
    condition?: Child<Kind.Expression> | Leaf | string;
    /** One of `expression`, `variable_declaration`, or `,` */
    initializer?: Many<Child<Kind.Expression | "variable_declaration"> | Leaf | string | ",">;
    /** `expression`, or `,` */
    update?: Many<Child<Kind.Expression> | Leaf | string | ",">;
  }
  /**
   * The input of `b.foreachStatement()`: a `foreach_statement`.
   *
   * ```text
   * [await] foreach ( (‹type› ‹left› | ‹left›) in ‹right› ) ‹body›
   * ```
   */
  export interface ForeachStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** One of `expression`, `identifier`, `tuple_pattern` */
    left: Child<Kind.Expression | "identifier" | "tuple_pattern"> | Leaf | string;
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** Prints the `await` keyword. */
    await?: boolean;
  }
  /**
   * The input of `b.fromClause()`: a `from_clause`.
   *
   * ```text
   * from [‹type›] ‹name› in expression
   * ```
   */
  export interface FromClause {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.functionPointerParameter()`: a `function_pointer_parameter`.
   *
   * ```text
   * [ref | out | in] ‹type›
   * ```
   */
  export interface FunctionPointerParameter {
    /** One of `alias_qualified_name`, `array_type`, `function_pointer_type`, `generic_name`, `identifier`, `implicit_type`, … */
    type:
      | Child<
          | "alias_qualified_name"
          | "array_type"
          | "function_pointer_type"
          | "generic_name"
          | "identifier"
          | "implicit_type"
          | "nullable_type"
          | "pointer_type"
          | "predefined_type"
          | "qualified_name"
          | "tuple_type"
        >
      | Leaf
      | string;
    /** Prints the `in` keyword. */
    in?: boolean;
    /** Prints the `out` keyword. */
    out?: boolean;
    /** Prints the `ref` keyword. */
    ref?: boolean;
  }
  /**
   * The input of `b.functionPointerType()`: a `function_pointer_type`.
   *
   * ```text
   * delegate * [calling_convention] < [function_pointer_parameter ,…] ‹returns› >
   * ```
   */
  export interface FunctionPointerType {
    /** `type` */
    returns: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `calling_convention`, `function_pointer_parameter` */
    children?: Child<"calling_convention" | "function_pointer_parameter">[];
  }
  /**
   * The input of `b.genericName()`: a `generic_name`.
   *
   * ```text
   * identifier type_argument_list
   * ```
   */
  export interface GenericName {
    /** The children, in order. Each is one of `identifier`, `type_argument_list` */
    children?: (Child<"identifier" | "type_argument_list"> | Leaf | string)[];
  }
  /**
   * The input of `b.globalAttribute()`: a `global_attribute`.
   *
   * ```text
   * [ (assembly | module) : attribute [, attribute…] [,] ]
   * ```
   */
  export interface GlobalAttribute {
    /** The children, in order. Each is `attribute` */
    children: Child<"attribute">[];
    /** Prints the `assembly` keyword. */
    assembly?: boolean;
    /** Prints the `module` keyword. */
    module?: boolean;
  }
  /**
   * The input of `b.globalStatement()`: a `global_statement`.
   *
   * ```text
   * statement
   * ```
   */
  export interface GlobalStatement {
    /** The children, in order. Each is `statement` */
    children: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.gotoStatement()`: a `goto_statement`.
   *
   * ```text
   * goto [case | default] [expression] ;
   * ```
   */
  export interface GotoStatement {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `case` keyword. */
    case?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
  }
  /**
   * The input of `b.groupClause()`: a `group_clause`.
   *
   * ```text
   * group expression by expression
   * ```
   */
  export interface GroupClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.ifStatement()`: a `if_statement`.
   *
   * ```text
   * if ( ‹condition› ) ‹consequence› [else ‹alternative›]
   * ```
   */
  export interface IfStatement {
    /** `statement` */
    alternative?: Child<Kind.Statement> | Leaf | string;
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
    /** `statement` */
    consequence: Child<Kind.Statement> | Leaf | string;
  }
  /**
   * The input of `b.implicitArrayCreationExpression()`: a `implicit_array_creation_expression`.
   *
   * ```text
   * new [ [,…] ] initializer_expression
   * ```
   */
  export interface ImplicitArrayCreationExpression {
    /** The children, in order. Each is `initializer_expression` */
    children?: Child<"initializer_expression">[];
  }
  /**
   * The input of `b.implicitObjectCreationExpression()`: a `implicit_object_creation_expression`.
   *
   * ```text
   * new argument_list [initializer_expression]
   * ```
   */
  export interface ImplicitObjectCreationExpression {
    /** The children, in order. Each is one of `argument_list`, `initializer_expression` */
    children?: Child<"argument_list" | "initializer_expression">[];
  }
  /**
   * The input of `b.implicitStackallocExpression()`: a `implicit_stackalloc_expression`.
   *
   * ```text
   * stackalloc [ ] initializer_expression
   * ```
   */
  export interface ImplicitStackallocExpression {
    /** The children, in order. Each is `initializer_expression` */
    children?: Child<"initializer_expression">[];
  }
  /**
   * The input of `b.indexerDeclaration()`: a `indexer_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹type› [explicit_interface_specifier] this ‹parameters› (‹accessors› | ‹value› ;)
   * ```
   */
  export interface IndexerDeclaration {
    /** `accessor_list`. Leave it out for an empty `accessor_list`. */
    accessors?: Child<"accessor_list">;
    /** `bracketed_parameter_list`. Leave it out for an empty `bracketed_parameter_list`. */
    parameters?: Child<"bracketed_parameter_list">;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `arrow_expression_clause` */
    value?: Child<"arrow_expression_clause">;
    /** The children, in order. Each is one of `attribute_list`, `explicit_interface_specifier`, `modifier` */
    children?: (
      | Child<"attribute_list" | "explicit_interface_specifier" | "modifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.initializerExpression()`: a `initializer_expression`.
   *
   * ```text
   * { [expression [, expression…]] [,] }
   * ```
   */
  export interface InitializerExpression {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.interfaceDeclaration()`: a `interface_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] interface ‹name› [‹typeParameters›] [base_list] [type_parameter_constraints_clause…] ‹body›
   * ```
   */
  export interface InterfaceDeclaration {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `type_parameter_list` */
    typeParameters?: Child<"type_parameter_list">;
    /** The children, in order. Each is one of `attribute_list`, `base_list`, `modifier`, `type_parameter_constraints_clause` */
    children?: (
      | Child<"attribute_list" | "base_list" | "modifier" | "type_parameter_constraints_clause">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.interpolatedStringExpression()`: a `interpolated_string_expression`.
   *
   * ```text
   * (interpolation_start " [(string_content | escape_sequence | interpolation)…] " | interpolation_start " [(string_content | interpolation)…] …
   * ```
   */
  export interface InterpolatedStringExpression {
    /** The children, in order. Each is one of `escape_sequence`, `interpolation`, `interpolation_quote`, `interpolation_start`, `string_content` */
    children: (
      | Child<
          | "escape_sequence"
          | "interpolation"
          | "interpolation_quote"
          | "interpolation_start"
          | "string_content"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.interpolation()`: a `interpolation`.
   *
   * ```text
   * interpolation_brace expression [interpolation_alignment_clause] [interpolation_format_clause] interpolation_brace
   * ```
   */
  export interface Interpolation {
    /** The children, in order. Each is one of `expression`, `interpolation_alignment_clause`, `interpolation_brace`, `interpolation_format_clause` */
    children: (
      | Child<
          | Kind.Expression
          | "interpolation_alignment_clause"
          | "interpolation_brace"
          | "interpolation_format_clause"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.interpolationAlignmentClause()`: a `interpolation_alignment_clause`.
   *
   * ```text
   * , expression
   * ```
   */
  export interface InterpolationAlignmentClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.invocationExpression()`: a `invocation_expression`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   */
  export interface InvocationExpression {
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list">;
    /** `expression` */
    function: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.isExpression()`: a `is_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface IsExpression {
    /** `expression` */
    left: Child<Kind.Expression> | Leaf | string;
    /** `is` */
    operator: "is";
    /** `type` */
    right: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.isPatternExpression()`: a `is_pattern_expression`.
   *
   * ```text
   * ‹expression› is ‹pattern›
   * ```
   */
  export interface IsPatternExpression {
    /** `expression` */
    expression: Child<Kind.Expression> | Leaf | string;
    /** `pattern` */
    pattern: Child<Kind.Pattern> | Leaf | string;
  }
  /**
   * The input of `b.joinClause()`: a `join_clause`.
   *
   * ```text
   * join [‹type›] identifier in expression on expression equals expression [join_into_clause]
   * ```
   */
  export interface JoinClause {
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `expression`, `identifier`, `join_into_clause` */
    children: (Child<Kind.Expression | "identifier" | "join_into_clause"> | Leaf | string)[];
  }
  /**
   * The input of `b.joinIntoClause()`: a `join_into_clause`.
   *
   * ```text
   * into identifier
   * ```
   */
  export interface JoinIntoClause {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.labeledStatement()`: a `labeled_statement`.
   *
   * ```text
   * identifier : statement
   * ```
   */
  export interface LabeledStatement {
    /** The children, in order. Each is one of `identifier`, `statement` */
    children: (Child<"identifier" | Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.lambdaExpression()`: a `lambda_expression`.
   *
   * ```text
   * [attribute_list…] [modifier…] [‹type›] ‹parameters› => ‹body›
   * ```
   */
  export interface LambdaExpression {
    /** One of `block`, `expression`. Leave it out for an empty `block`. */
    body?: Child<"block" | Kind.Expression> | Leaf | string;
    /** One of `implicit_parameter`, `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"implicit_parameter" | "parameter_list"> | Leaf | string;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `modifier` */
    children?: (Child<"attribute_list" | "modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.letClause()`: a `let_clause`.
   *
   * ```text
   * let identifier = expression
   * ```
   */
  export interface LetClause {
    /** The children, in order. Each is one of `expression`, `identifier` */
    children: (Child<Kind.Expression | "identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.listPattern()`: a `list_pattern`.
   *
   * ```text
   * [ [(pattern | ..) [, (pattern | ..)…] [,]] ]
   * ```
   */
  export interface ListPattern {
    /** The children, in order. Each is `pattern` */
    children?: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.localDeclarationStatement()`: a `local_declaration_statement`.
   *
   * ```text
   * [await] [using] [modifier…] variable_declaration ;
   * ```
   */
  export interface LocalDeclarationStatement {
    /** The children, in order. Each is one of `modifier`, `variable_declaration` */
    children: (Child<"modifier" | "variable_declaration"> | Leaf | string)[];
    /** Prints the `await` keyword. */
    await?: boolean;
    /** Prints the `using` keyword. */
    using?: boolean;
  }
  /**
   * The input of `b.localFunctionStatement()`: a `local_function_statement`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹type› ‹name› [‹typeParameters›] ‹parameters› [type_parameter_constraints_clause…] (‹body› | ‹body› ; | ;)
   * ```
   */
  export interface LocalFunctionStatement {
    /** One of `arrow_expression_clause`, `block`. Leave it out for an empty `block`. */
    body?: Child<"arrow_expression_clause" | "block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `type_parameter_list` */
    typeParameters?: Child<"type_parameter_list">;
    /** The children, in order. Each is one of `attribute_list`, `modifier`, `type_parameter_constraints_clause` */
    children?: (
      | Child<"attribute_list" | "modifier" | "type_parameter_constraints_clause">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.lockStatement()`: a `lock_statement`.
   *
   * ```text
   * lock ( expression ) statement
   * ```
   */
  export interface LockStatement {
    /** The children, in order. Each is one of `expression`, `statement` */
    children: (Child<Kind.Expression | Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.makerefExpression()`: a `makeref_expression`.
   *
   * ```text
   * __makeref ( expression )
   * ```
   */
  export interface MakerefExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.memberAccessExpression()`: a `member_access_expression`.
   *
   * ```text
   * ‹expression› (. | ->) ‹name›
   * ```
   */
  export interface MemberAccessExpression {
    /** One of `alias_qualified_name`, `expression`, `generic_name`, `identifier`, `predefined_type`, `qualified_name` */
    expression:
      | Child<
          | "alias_qualified_name"
          | Kind.Expression
          | "generic_name"
          | "identifier"
          | "predefined_type"
          | "qualified_name"
        >
      | Leaf
      | string;
    /** One of `generic_name`, `identifier` */
    name: Child<"generic_name" | "identifier"> | Leaf | string;
  }
  /**
   * The input of `b.memberBindingExpression()`: a `member_binding_expression`.
   *
   * ```text
   * . ‹name›
   * ```
   */
  export interface MemberBindingExpression {
    /** One of `generic_name`, `identifier` */
    name: Child<"generic_name" | "identifier"> | Leaf | string;
  }
  /**
   * The input of `b.methodDeclaration()`: a `method_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹returns› [explicit_interface_specifier] ‹name› [‹typeParameters›] ‹parameters› [type_parameter_constraints_c…
   * ```
   */
  export interface MethodDeclaration {
    /** One of `arrow_expression_clause`, `block`. Leave it out for an empty `block`. */
    body?: Child<"arrow_expression_clause" | "block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** `type` */
    returns: Child<Kind.Type> | Leaf | string;
    /** `type_parameter_list` */
    typeParameters?: Child<"type_parameter_list">;
    /** The children, in order. Each is one of `attribute_list`, `explicit_interface_specifier`, `modifier`, `type_parameter_constraints_clause` */
    children?: (
      | Child<
          | "attribute_list"
          | "explicit_interface_specifier"
          | "modifier"
          | "type_parameter_constraints_clause"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.namespaceDeclaration()`: a `namespace_declaration`.
   *
   * ```text
   * namespace ‹name› ‹body›
   * ```
   */
  export interface NamespaceDeclaration {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** One of `alias_qualified_name`, `generic_name`, `identifier`, `qualified_name` */
    name:
      | Child<"alias_qualified_name" | "generic_name" | "identifier" | "qualified_name">
      | Leaf
      | string;
  }
  /**
   * The input of `b.negatedPattern()`: a `negated_pattern`.
   *
   * ```text
   * not pattern
   * ```
   */
  export interface NegatedPattern {
    /** The children, in order. Each is `pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.nullableType()`: a `nullable_type`.
   *
   * ```text
   * ‹type› ?
   * ```
   */
  export interface NullableType {
    /** One of `alias_qualified_name`, `array_type`, `generic_name`, `identifier`, `predefined_type`, `qualified_name`, … */
    type:
      | Child<
          | "alias_qualified_name"
          | "array_type"
          | "generic_name"
          | "identifier"
          | "predefined_type"
          | "qualified_name"
          | "tuple_type"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.objectCreationExpression()`: a `object_creation_expression`.
   *
   * ```text
   * new ‹type› [‹arguments›] [‹initializer›]
   * ```
   */
  export interface ObjectCreationExpression {
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list">;
    /** `initializer_expression`. Leave it out for an empty `initializer_expression`. */
    initializer?: Child<"initializer_expression">;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.operatorDeclaration()`: a `operator_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹type› [explicit_interface_specifier] operator [checked] ‹operator› ‹parameters› (‹body› | ‹body› ; | ;)
   * ```
   */
  export interface OperatorDeclaration {
    /** One of `arrow_expression_clause`, `block`. Leave it out for an empty `block`. */
    body?: Child<"arrow_expression_clause" | "block">;
    /** `!`, `!=`, `%`, `&`, `*`, `+`, … */
    operator:
      | "!"
      | "!="
      | "%"
      | "&"
      | "*"
      | "+"
      | "++"
      | "-"
      | "--"
      | "/"
      | "<"
      | "<<"
      | "<="
      | "=="
      | ">"
      | ">="
      | ">>"
      | ">>>"
      | "^"
      | "false"
      | "true"
      | "|"
      | "~";
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `explicit_interface_specifier`, `modifier` */
    children?: (
      | Child<"attribute_list" | "explicit_interface_specifier" | "modifier">
      | Leaf
      | string
    )[];
    /** Prints the `checked` keyword. */
    checked?: boolean;
  }
  /**
   * The input of `b.orPattern()`: a `or_pattern`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface OrPattern {
    /** `pattern` */
    left: Child<Kind.Pattern> | Leaf | string;
    /** `or` */
    operator: "or";
    /** `pattern` */
    right: Child<Kind.Pattern> | Leaf | string;
  }
  /**
   * The input of `b.orderByClause()`: a `order_by_clause`.
   *
   * ```text
   * orderby expression [ascending | descending] [, expression [ascending | descending]…]
   * ```
   */
  export interface OrderByClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `ascending` keyword. */
    ascending?: boolean;
    /** Prints the `descending` keyword. */
    descending?: boolean;
  }
  /**
   * The input of `b.parameter()`: a `parameter`.
   *
   * ```text
   * [attribute_list…] [[modifier…] ‹type›] ‹name› [= expression]
   * ```
   */
  export interface Parameter {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `expression`, `modifier` */
    children?: (Child<"attribute_list" | Kind.Expression | "modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.parameterList()`: a `parameter_list`.
   *
   * ```text
   * ( [(parameter | [attribute_list…] params ‹type› ‹name›) [, (parameter | [attribute_list…] params ‹type› ‹name›)…]] )
   * ```
   */
  export interface ParameterList {
    /** `identifier` */
    name?: Many<Child<"identifier"> | Leaf | string>;
    /** One of `array_type`, `nullable_type` */
    type?: Many<Child<"array_type" | "nullable_type">>;
    /** The children, in order. Each is one of `attribute_list`, `parameter` */
    children?: Child<"attribute_list" | "parameter">[];
  }
  /**
   * The input of `b.parenthesizedExpression()`: a `parenthesized_expression`.
   *
   * ```text
   * ( non_lvalue_expression )
   * ```
   */
  export interface ParenthesizedExpression {
    /** The children, in order. Each is one of `boolean_literal`, `character_literal`, `integer_literal`, `lvalue_expression`, `non_lvalue_expression`, `unary_expression` */
    children: (
      | Child<
          | "boolean_literal"
          | "character_literal"
          | "integer_literal"
          | Kind.LvalueExpression
          | Kind.NonLvalueExpression
          | "unary_expression"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.parenthesizedPattern()`: a `parenthesized_pattern`.
   *
   * ```text
   * ( pattern )
   * ```
   */
  export interface ParenthesizedPattern {
    /** The children, in order. Each is `pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.parenthesizedVariableDesignation()`: a `parenthesized_variable_designation`.
   *
   * ```text
   * ( [(discard | parenthesized_variable_designation | ‹name›) [, (discard | parenthesized_variable_designation | ‹name›)…]] )
   * ```
   */
  export interface ParenthesizedVariableDesignation {
    /** `identifier` */
    name?: Many<Child<"identifier"> | Leaf | string>;
    /** The children, in order. Each is one of `discard`, `parenthesized_variable_designation`, `identifier` */
    children?: (
      | Child<"discard" | "parenthesized_variable_designation" | "identifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.pointerType()`: a `pointer_type`.
   *
   * ```text
   * ‹type› *
   * ```
   */
  export interface PointerType {
    /** One of `alias_qualified_name`, `function_pointer_type`, `generic_name`, `identifier`, `nullable_type`, `pointer_type`, … */
    type:
      | Child<
          | "alias_qualified_name"
          | "function_pointer_type"
          | "generic_name"
          | "identifier"
          | "nullable_type"
          | "pointer_type"
          | "predefined_type"
          | "qualified_name"
          | "tuple_type"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.positionalPatternClause()`: a `positional_pattern_clause`.
   *
   * ```text
   * ( [subpattern , subpattern…] )
   * ```
   */
  export interface PositionalPatternClause {
    /** The children, in order. Each is `subpattern` */
    children?: Child<"subpattern">[];
  }
  /**
   * The input of `b.postfixUnaryExpression()`: a `postfix_unary_expression`.
   *
   * ```text
   * (expression ++ | expression -- | expression !)
   * ```
   */
  export interface PostfixUnaryExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `!` keyword. */
    "!"?: boolean;
  }
  /**
   * The input of `b.prefixUnaryExpression()`: a `prefix_unary_expression`.
   *
   * ```text
   * (++ | -- | + | - | ! | ~ | & | ^) expression
   * ```
   */
  export interface PrefixUnaryExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `!` keyword. */
    "!"?: boolean;
  }
  /**
   * The input of `b.preprocDefine()`: a `preproc_define`.
   *
   * ```text
   * #define preproc_arg ‹text›
   * ```
   */
  export interface PreprocDefine {
    /** The children, in order. Each is `preproc_arg` */
    children: (Child<"preproc_arg"> | Leaf | string)[];
  }
  /**
   * The input of `b.preprocElif()`: a `preproc_elif`.
   *
   * ```text
   * #elif ‹condition› ‹text› [declaration…] [‹alternative›]
   * ```
   */
  export interface PreprocElif {
    /** One of `preproc_elif`, `preproc_else` */
    alternative?: Child<"preproc_elif" | "preproc_else">;
    /** One of `binary_expression`, `boolean_literal`, `character_literal`, `identifier`, `integer_literal`, `parenthesized_expression`, … */
    condition:
      | Child<
          | "binary_expression"
          | "boolean_literal"
          | "character_literal"
          | "identifier"
          | "integer_literal"
          | "parenthesized_expression"
          | Kind.LvalueExpression
          | Kind.NonLvalueExpression
          | "unary_expression"
        >
      | Leaf
      | string;
    /** The children, in order. Each is one of `declaration`, `enum_member_declaration`, `expression`, `extern_alias_directive`, `file_scoped_namespace_declaration`, `global_attribute`, … */
    children?: (
      | Child<
          | Kind.Declaration
          | "enum_member_declaration"
          | Kind.Expression
          | "extern_alias_directive"
          | "file_scoped_namespace_declaration"
          | "global_attribute"
          | Kind.Statement
          | Kind.TypeDeclaration
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.preprocElse()`: a `preproc_else`.
   *
   * ```text
   * #else [declaration…]
   * ```
   */
  export interface PreprocElse {
    /** The children, in order. Each is one of `declaration`, `enum_member_declaration`, `expression`, `extern_alias_directive`, `file_scoped_namespace_declaration`, `global_attribute`, … */
    children?: (
      | Child<
          | Kind.Declaration
          | "enum_member_declaration"
          | Kind.Expression
          | "extern_alias_directive"
          | "file_scoped_namespace_declaration"
          | "global_attribute"
          | Kind.Statement
          | Kind.TypeDeclaration
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.preprocEndregion()`: a `preproc_endregion`.
   *
   * ```text
   * #endregion [‹content›] ‹text›
   * ```
   */
  export interface PreprocEndregion {
    /** `preproc_arg` */
    content?: Child<"preproc_arg"> | Leaf | string;
  }
  /**
   * The input of `b.preprocError()`: a `preproc_error`.
   *
   * ```text
   * #error preproc_arg ‹text›
   * ```
   */
  export interface PreprocError {
    /** The children, in order. Each is `preproc_arg` */
    children: (Child<"preproc_arg"> | Leaf | string)[];
  }
  /**
   * The input of `b.preprocIf()`: a `preproc_if`.
   *
   * ```text
   * #if ‹condition› ‹text› [declaration…] [‹alternative›] #endif
   * ```
   */
  export interface PreprocIf {
    /** One of `preproc_elif`, `preproc_else` */
    alternative?: Child<"preproc_elif" | "preproc_else">;
    /** One of `binary_expression`, `boolean_literal`, `character_literal`, `identifier`, `integer_literal`, `parenthesized_expression`, … */
    condition:
      | Child<
          | "binary_expression"
          | "boolean_literal"
          | "character_literal"
          | "identifier"
          | "integer_literal"
          | "parenthesized_expression"
          | Kind.LvalueExpression
          | Kind.NonLvalueExpression
          | "unary_expression"
        >
      | Leaf
      | string;
    /** The children, in order. Each is one of `declaration`, `enum_member_declaration`, `expression`, `extern_alias_directive`, `file_scoped_namespace_declaration`, `global_attribute`, … */
    children?: (
      | Child<
          | Kind.Declaration
          | "enum_member_declaration"
          | Kind.Expression
          | "extern_alias_directive"
          | "file_scoped_namespace_declaration"
          | "global_attribute"
          | Kind.Statement
          | Kind.TypeDeclaration
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.preprocLine()`: a `preproc_line`.
   *
   * ```text
   * #line (default | hidden | integer_literal [string_literal] | ( integer_literal , integer_literal ) - ( integer_literal , integer_literal ) …
   * ```
   */
  export interface PreprocLine {
    /** The children, in order. Each is one of `integer_literal`, `string_literal` */
    children?: (Child<"integer_literal" | "string_literal"> | Leaf | string)[];
    /** Prints the `default` keyword. */
    default?: boolean;
    /** Prints the `hidden` keyword. */
    hidden?: boolean;
  }
  /**
   * The input of `b.preprocPragma()`: a `preproc_pragma`.
   *
   * ```text
   * #pragma (warning (disable | restore) [(identifier | integer_literal) [, (identifier | integer_literal)…]] | checksum string_literal string_…
   * ```
   */
  export interface PreprocPragma {
    /** The children, in order. Each is one of `identifier`, `integer_literal`, `string_literal` */
    children?: (Child<"identifier" | "integer_literal" | "string_literal"> | Leaf | string)[];
    /** Prints the `disable` keyword. */
    disable?: boolean;
    /** Prints the `restore` keyword. */
    restore?: boolean;
    /** Prints the `warning` keyword. */
    warning?: boolean;
  }
  /**
   * The input of `b.preprocRegion()`: a `preproc_region`.
   *
   * ```text
   * #region [‹content›] ‹text›
   * ```
   */
  export interface PreprocRegion {
    /** `preproc_arg` */
    content?: Child<"preproc_arg"> | Leaf | string;
  }
  /**
   * The input of `b.preprocUndef()`: a `preproc_undef`.
   *
   * ```text
   * #undef preproc_arg ‹text›
   * ```
   */
  export interface PreprocUndef {
    /** The children, in order. Each is `preproc_arg` */
    children: (Child<"preproc_arg"> | Leaf | string)[];
  }
  /**
   * The input of `b.preprocWarning()`: a `preproc_warning`.
   *
   * ```text
   * #warning preproc_arg ‹text›
   * ```
   */
  export interface PreprocWarning {
    /** The children, in order. Each is `preproc_arg` */
    children: (Child<"preproc_arg"> | Leaf | string)[];
  }
  /**
   * The input of `b.primaryConstructorBaseType()`: a `primary_constructor_base_type`.
   *
   * ```text
   * ‹type› argument_list
   * ```
   */
  export interface PrimaryConstructorBaseType {
    /** One of `alias_qualified_name`, `generic_name`, `identifier`, `qualified_name` */
    type:
      | Child<"alias_qualified_name" | "generic_name" | "identifier" | "qualified_name">
      | Leaf
      | string;
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
  }
  /**
   * The input of `b.propertyDeclaration()`: a `property_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹type› [explicit_interface_specifier] ‹name› (‹accessors› [= ‹value› ;] | ‹value› ;)
   * ```
   */
  export interface PropertyDeclaration {
    /** `accessor_list`. Leave it out for an empty `accessor_list`. */
    accessors?: Child<"accessor_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** One of `arrow_expression_clause`, `expression` */
    value?: Child<"arrow_expression_clause" | Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `explicit_interface_specifier`, `modifier` */
    children?: (
      | Child<"attribute_list" | "explicit_interface_specifier" | "modifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.propertyPatternClause()`: a `property_pattern_clause`.
   *
   * ```text
   * { [subpattern [, subpattern…]] [,] }
   * ```
   */
  export interface PropertyPatternClause {
    /** The children, in order. Each is `subpattern` */
    children?: Child<"subpattern">[];
  }
  /**
   * The input of `b.qualifiedName()`: a `qualified_name`.
   *
   * ```text
   * ‹qualifier› . ‹name›
   * ```
   */
  export interface QualifiedName {
    /** One of `generic_name`, `identifier` */
    name: Child<"generic_name" | "identifier"> | Leaf | string;
    /** One of `alias_qualified_name`, `generic_name`, `identifier`, `qualified_name` */
    qualifier:
      | Child<"alias_qualified_name" | "generic_name" | "identifier" | "qualified_name">
      | Leaf
      | string;
  }
  /**
   * The input of `b.queryExpression()`: a `query_expression`.
   *
   * ```text
   * from_clause [(from_clause | join_clause | let_clause | order_by_clause | where_clause)…] (group_clause | select_clause) [into identifier [(…
   * ```
   */
  export interface QueryExpression {
    /** The children, in order. Each is one of `from_clause`, `group_clause`, `identifier`, `join_clause`, `let_clause`, `order_by_clause`, … */
    children: (
      | Child<
          | "from_clause"
          | "group_clause"
          | "identifier"
          | "join_clause"
          | "let_clause"
          | "order_by_clause"
          | "select_clause"
          | "where_clause"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.rangeExpression()`: a `range_expression`.
   *
   * ```text
   * [expression] .. [expression]
   * ```
   */
  export interface RangeExpression {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.rawStringLiteral()`: a `raw_string_literal`.
   *
   * ```text
   * [‹text›]
   * ```
   */
  export interface RawStringLiteral {
    /** The children, in order. Each is one of `raw_string_content`, `raw_string_end`, `raw_string_start` */
    children: (
      | Child<"raw_string_content" | "raw_string_end" | "raw_string_start">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.recordDeclaration()`: a `record_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] record [class | struct] ‹name› [type_parameter_list] [parameter_list] [base_list] [type_parameter_constraints…
   * ```
   */
  export interface RecordDeclaration {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `base_list`, `modifier`, `parameter_list`, `type_parameter_constraints_clause`, `type_parameter_list` */
    children?: (
      | Child<
          | "attribute_list"
          | "base_list"
          | "modifier"
          | "parameter_list"
          | "type_parameter_constraints_clause"
          | "type_parameter_list"
        >
      | Leaf
      | string
    )[];
    /** Prints the `class` keyword. */
    class?: boolean;
    /** Prints the `struct` keyword. */
    struct?: boolean;
  }
  /**
   * The input of `b.recursivePattern()`: a `recursive_pattern`.
   *
   * ```text
   * [‹type›] (positional_pattern_clause [property_pattern_clause] | property_pattern_clause) [discard | parenthesized_variable_designation | ‹n…
   * ```
   */
  export interface RecursivePattern {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `discard`, `parenthesized_variable_designation`, `identifier`, `positional_pattern_clause`, `property_pattern_clause` */
    children?: (
      | Child<
          | "discard"
          | "parenthesized_variable_designation"
          | "identifier"
          | "positional_pattern_clause"
          | "property_pattern_clause"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.refExpression()`: a `ref_expression`.
   *
   * ```text
   * ref expression
   * ```
   */
  export interface RefExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.refType()`: a `ref_type`.
   *
   * ```text
   * ref [readonly] ‹type›
   * ```
   */
  export interface RefType {
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** Prints the `readonly` keyword. */
    readonly?: boolean;
  }
  /**
   * The input of `b.reftypeExpression()`: a `reftype_expression`.
   *
   * ```text
   * __reftype ( expression )
   * ```
   */
  export interface ReftypeExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.refvalueExpression()`: a `refvalue_expression`.
   *
   * ```text
   * __refvalue ( ‹value› , ‹type› )
   * ```
   */
  export interface RefvalueExpression {
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.relationalPattern()`: a `relational_pattern`.
   *
   * ```text
   * (< expression | <= expression | > expression | >= expression)
   * ```
   */
  export interface RelationalPattern {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.returnStatement()`: a `return_statement`.
   *
   * ```text
   * return [expression] ;
   * ```
   */
  export interface ReturnStatement {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.scopedType()`: a `scoped_type`.
   *
   * ```text
   * scoped ‹type›
   * ```
   */
  export interface ScopedType {
    /** One of `alias_qualified_name`, `generic_name`, `identifier`, `qualified_name`, `ref_type` */
    type:
      | Child<
          "alias_qualified_name" | "generic_name" | "identifier" | "qualified_name" | "ref_type"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.selectClause()`: a `select_clause`.
   *
   * ```text
   * select expression
   * ```
   */
  export interface SelectClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.sizeofExpression()`: a `sizeof_expression`.
   *
   * ```text
   * sizeof ( ‹type› )
   * ```
   */
  export interface SizeofExpression {
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.stackallocExpression()`: a `stackalloc_expression`.
   *
   * ```text
   * stackalloc ‹type› [initializer_expression]
   * ```
   */
  export interface StackallocExpression {
    /** `array_type` */
    type: Child<"array_type">;
    /** The children, in order. Each is `initializer_expression` */
    children?: Child<"initializer_expression">[];
  }
  /**
   * The input of `b.stringLiteral()`: a `string_literal`.
   *
   * ```text
   * " [(string_literal_content | escape_sequence)…] " [string_literal_encoding]
   * ```
   */
  export interface StringLiteral {
    /** The children, in order. Each is one of `escape_sequence`, `string_literal_content`, `string_literal_encoding` */
    children?: (
      | Child<"escape_sequence" | "string_literal_content" | "string_literal_encoding">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.structDeclaration()`: a `struct_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] [ref] struct ‹name› [type_parameter_list] [parameter_list] [base_list] [type_parameter_constraints_clause…] ‹…
   * ```
   */
  export interface StructDeclaration {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `attribute_list`, `base_list`, `modifier`, `parameter_list`, `type_parameter_constraints_clause`, `type_parameter_list` */
    children?: (
      | Child<
          | "attribute_list"
          | "base_list"
          | "modifier"
          | "parameter_list"
          | "type_parameter_constraints_clause"
          | "type_parameter_list"
        >
      | Leaf
      | string
    )[];
    /** Prints the `ref` keyword. */
    ref?: boolean;
  }
  /**
   * The input of `b.subpattern()`: a `subpattern`.
   *
   * ```text
   * [expression :] pattern
   * ```
   */
  export interface Subpattern {
    /** The children, in order. Each is one of `expression`, `pattern` */
    children: (Child<Kind.Expression | Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.switchBody()`: a `switch_body`.
   *
   * ```text
   * { [switch_section…] }
   * ```
   */
  export interface SwitchBody {
    /** The children, in order. Each is `switch_section` */
    children?: Child<"switch_section">[];
  }
  /**
   * The input of `b.switchExpression()`: a `switch_expression`.
   *
   * ```text
   * expression switch { [switch_expression_arm [, switch_expression_arm…]] [,] }
   * ```
   */
  export interface SwitchExpression {
    /** The children, in order. Each is one of `expression`, `switch_expression_arm` */
    children: (Child<Kind.Expression | "switch_expression_arm"> | Leaf | string)[];
  }
  /**
   * The input of `b.switchExpressionArm()`: a `switch_expression_arm`.
   *
   * ```text
   * pattern [when_clause] => expression
   * ```
   */
  export interface SwitchExpressionArm {
    /** The children, in order. Each is one of `expression`, `pattern`, `when_clause` */
    children: (Child<Kind.Expression | Kind.Pattern | "when_clause"> | Leaf | string)[];
  }
  /**
   * The input of `b.switchSection()`: a `switch_section`.
   *
   * ```text
   * (case (expression | pattern [when_clause]) | default) : [statement…]
   * ```
   */
  export interface SwitchSection {
    /** The children, in order. Each is one of `expression`, `pattern`, `statement`, `when_clause` */
    children?: (
      | Child<Kind.Expression | Kind.Pattern | Kind.Statement | "when_clause">
      | Leaf
      | string
    )[];
    /** Prints the `case` keyword. */
    case?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
  }
  /**
   * The input of `b.switchStatement()`: a `switch_statement`.
   *
   * ```text
   * switch (( ‹value› ) | ‹value›) ‹body›
   * ```
   */
  export interface SwitchStatement {
    /** `switch_body`. Leave it out for an empty `switch_body`. */
    body?: Child<"switch_body">;
    /** One of `expression`, `tuple_expression` */
    value: Child<Kind.Expression | "tuple_expression"> | Leaf | string;
  }
  /**
   * The input of `b.throwExpression()`: a `throw_expression`.
   *
   * ```text
   * throw expression
   * ```
   */
  export interface ThrowExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.throwStatement()`: a `throw_statement`.
   *
   * ```text
   * throw [expression] ;
   * ```
   */
  export interface ThrowStatement {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.tryStatement()`: a `try_statement`.
   *
   * ```text
   * try ‹body› [catch_clause…] [finally_clause]
   * ```
   */
  export interface TryStatement {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** The children, in order. Each is one of `catch_clause`, `finally_clause` */
    children?: Child<"catch_clause" | "finally_clause">[];
  }
  /**
   * The input of `b.tupleElement()`: a `tuple_element`.
   *
   * ```text
   * ‹type› [‹name›]
   * ```
   */
  export interface TupleElement {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.tupleExpression()`: a `tuple_expression`.
   *
   * ```text
   * ( argument , argument… )
   * ```
   */
  export interface TupleExpression {
    /** The children, in order. Each is `argument` */
    children: Child<"argument">[];
  }
  /**
   * The input of `b.tuplePattern()`: a `tuple_pattern`.
   *
   * ```text
   * ( (‹name› | discard | tuple_pattern) [, (‹name› | discard | tuple_pattern)…] )
   * ```
   */
  export interface TuplePattern {
    /** `identifier` */
    name?: Many<Child<"identifier"> | Leaf | string>;
    /** The children, in order. Each is one of `discard`, `tuple_pattern` */
    children?: (Child<"discard" | "tuple_pattern"> | Leaf | string)[];
  }
  /**
   * The input of `b.tupleType()`: a `tuple_type`.
   *
   * ```text
   * ( tuple_element , tuple_element… )
   * ```
   */
  export interface TupleType {
    /** The children, in order. Each is `tuple_element` */
    children: Child<"tuple_element">[];
  }
  /**
   * The input of `b.typeArgumentList()`: a `type_argument_list`.
   *
   * ```text
   * < ([,…] | type [, type…]) >
   * ```
   */
  export interface TypeArgumentList {
    /** The children, in order. Each is `type` */
    children?: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.typeParameter()`: a `type_parameter`.
   *
   * ```text
   * [attribute_list…] [in | out] ‹name›
   * ```
   */
  export interface TypeParameter {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `attribute_list` */
    children?: Child<"attribute_list">[];
    /** Prints the `in` keyword. */
    in?: boolean;
    /** Prints the `out` keyword. */
    out?: boolean;
  }
  /**
   * The input of `b.typeParameterConstraint()`: a `type_parameter_constraint`.
   *
   * ```text
   * (class [?] | struct | notnull | unmanaged | constructor_constraint | ‹type›)
   * ```
   */
  export interface TypeParameterConstraint {
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is `constructor_constraint` */
    children?: (Child<"constructor_constraint"> | Leaf | string)[];
    /** Prints the `class ?` keyword. */
    "class ?"?: boolean;
    /** Prints the `notnull` keyword. */
    notnull?: boolean;
    /** Prints the `struct` keyword. */
    struct?: boolean;
    /** Prints the `unmanaged` keyword. */
    unmanaged?: boolean;
  }
  /**
   * The input of `b.typeParameterConstraintsClause()`: a `type_parameter_constraints_clause`.
   *
   * ```text
   * where identifier : type_parameter_constraint [, type_parameter_constraint…]
   * ```
   */
  export interface TypeParameterConstraintsClause {
    /** The children, in order. Each is one of `identifier`, `type_parameter_constraint` */
    children: (Child<"identifier" | "type_parameter_constraint"> | Leaf | string)[];
  }
  /**
   * The input of `b.typeParameterList()`: a `type_parameter_list`.
   *
   * ```text
   * < type_parameter [, type_parameter…] >
   * ```
   */
  export interface TypeParameterList {
    /** The children, in order. Each is `type_parameter` */
    children: Child<"type_parameter">[];
  }
  /**
   * The input of `b.typePattern()`: a `type_pattern`.
   *
   * ```text
   * ‹type›
   * ```
   */
  export interface TypePattern {
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.typeofExpression()`: a `typeof_expression`.
   *
   * ```text
   * typeof ( ‹type› )
   * ```
   */
  export interface TypeofExpression {
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.unaryExpression()`: a `unary_expression`.
   *
   * ```text
   * preproc_unary_expression
   * ```
   */
  export interface UnaryExpression {
    /** One of `binary_expression`, `boolean_literal`, `character_literal`, `identifier`, `integer_literal`, `parenthesized_expression`, … */
    argument:
      | Child<
          | "binary_expression"
          | "boolean_literal"
          | "character_literal"
          | "identifier"
          | "integer_literal"
          | "parenthesized_expression"
          | Kind.LvalueExpression
          | Kind.NonLvalueExpression
          | "unary_expression"
        >
      | Leaf
      | string;
    /** `!` */
    operator: "!";
  }
  /**
   * The input of `b.unsafeStatement()`: a `unsafe_statement`.
   *
   * ```text
   * unsafe block
   * ```
   */
  export interface UnsafeStatement {
    /** The children, in order. Each is `block` */
    children?: Child<"block">[];
  }
  /**
   * The input of `b.usingDirective()`: a `using_directive`.
   *
   * ```text
   * [global] using ([unsafe] ‹name› = type | [static] [unsafe] (alias_qualified_name | qualified_name | (identifier | generic_name))) ;
   * ```
   */
  export interface UsingDirective {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
    /** Prints the `global` keyword. */
    global?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
    /** Prints the `unsafe` keyword. */
    unsafe?: boolean;
  }
  /**
   * The input of `b.usingStatement()`: a `using_statement`.
   *
   * ```text
   * [await] using ( (variable_declaration | expression) ) ‹body›
   * ```
   */
  export interface UsingStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** The children, in order. Each is one of `expression`, `variable_declaration` */
    children: (Child<Kind.Expression | "variable_declaration"> | Leaf | string)[];
    /** Prints the `await` keyword. */
    await?: boolean;
  }
  /**
   * The input of `b.varPattern()`: a `var_pattern`.
   *
   * ```text
   * var (discard | parenthesized_variable_designation | ‹name›)
   * ```
   */
  export interface VarPattern {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `discard`, `parenthesized_variable_designation`, `identifier` */
    children?: (
      | Child<"discard" | "parenthesized_variable_designation" | "identifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.variableDeclaration()`: a `variable_declaration`.
   *
   * ```text
   * ‹type› variable_declarator [, variable_declarator…]
   * ```
   */
  export interface VariableDeclaration {
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is `variable_declarator` */
    children: Child<"variable_declarator">[];
  }
  /**
   * The input of `b.variableDeclarator()`: a `variable_declarator`.
   *
   * ```text
   * (‹name› | tuple_pattern) [bracketed_argument_list] [= expression]
   * ```
   */
  export interface VariableDeclarator {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `bracketed_argument_list`, `expression`, `tuple_pattern` */
    children?: (
      | Child<"bracketed_argument_list" | Kind.Expression | "tuple_pattern">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.whenClause()`: a `when_clause`.
   *
   * ```text
   * when expression
   * ```
   */
  export interface WhenClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.whereClause()`: a `where_clause`.
   *
   * ```text
   * where expression
   * ```
   */
  export interface WhereClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.whileStatement()`: a `while_statement`.
   *
   * ```text
   * while ( ‹condition› ) ‹body›
   * ```
   */
  export interface WhileStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.withExpression()`: a `with_expression`.
   *
   * ```text
   * expression with { [with_initializer [, with_initializer…]] }
   * ```
   */
  export interface WithExpression {
    /** The children, in order. Each is one of `expression`, `with_initializer` */
    children: (Child<Kind.Expression | "with_initializer"> | Leaf | string)[];
  }
  /**
   * The input of `b.withInitializer()`: a `with_initializer`.
   *
   * ```text
   * identifier = expression
   * ```
   */
  export interface WithInitializer {
    /** The children, in order. Each is one of `expression`, `identifier` */
    children: (Child<Kind.Expression | "identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.yieldStatement()`: a `yield_statement`.
   *
   * ```text
   * yield (return expression | break) ;
   * ```
   */
  export interface YieldStatement {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `break` keyword. */
    break?: boolean;
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `accessor_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹name› (‹body› | ‹body› ; | ;)
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   */
  accessorDeclaration(input: Input.AccessorDeclaration): Built<"accessor_declaration">;
  /**
   * Builds a `accessor_list`.
   *
   * ```text
   * { [accessor_declaration…] }
   * ```
   *
   * Optional: `children`.
   */
  accessorList(
    input?: Input.AccessorList | Child<"accessor_declaration">[],
  ): Built<"accessor_list">;
  /**
   * Builds a `alias_qualified_name`.
   *
   * ```text
   * ‹alias› :: ‹name›
   * ```
   *
   * Required: `alias`, `name`.
   */
  aliasQualifiedName(input: Input.AliasQualifiedName): Built<"alias_qualified_name">;
  /**
   * Builds a `and_pattern`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  andPattern(input: Input.AndPattern): Built<"and_pattern">;
  /**
   * Builds a `anonymous_method_expression`.
   *
   * ```text
   * [modifier…] delegate [‹parameters›] block
   * ```
   *
   * Optional: `parameters`, `children`.
   */
  anonymousMethodExpression(
    input?: Input.AnonymousMethodExpression | (Child<"block" | "modifier"> | Leaf | string)[],
  ): Built<"anonymous_method_expression">;
  /**
   * Builds a `anonymous_object_creation_expression`.
   *
   * ```text
   * new { [(identifier = expression | expression) [, (identifier = expression | expression)…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  anonymousObjectCreationExpression(
    input?:
      | Input.AnonymousObjectCreationExpression
      | (Child<Kind.Expression | "identifier"> | Leaf | string)[],
  ): Built<"anonymous_object_creation_expression">;
  /**
   * Builds a `argument`.
   *
   * ```text
   * [‹name› :] [ref | out | in] (expression | declaration_expression)
   * ```
   *
   * Required: `children`.
   * Optional: `name`.
   * Keywords: `in`, `out`, `ref`.
   */
  argument(
    input: Input.Argument | (Child<"declaration_expression" | Kind.Expression> | Leaf | string)[],
  ): Built<"argument">;
  /**
   * Builds a `argument_list`.
   *
   * ```text
   * ( [argument [, argument…]] )
   * ```
   *
   * Optional: `children`.
   */
  argumentList(input?: Input.ArgumentList | Child<"argument">[]): Built<"argument_list">;
  /**
   * Builds a `array_creation_expression`.
   *
   * ```text
   * new ‹type› [initializer_expression]
   * ```
   *
   * Required: `type`.
   * Optional: `children`.
   */
  arrayCreationExpression(input: Input.ArrayCreationExpression): Built<"array_creation_expression">;
  /**
   * Builds a `array_rank_specifier`.
   *
   * ```text
   * [ [[expression] [, [expression]…]] ]
   * ```
   *
   * Optional: `children`.
   */
  arrayRankSpecifier(
    input?: Input.ArrayRankSpecifier | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"array_rank_specifier">;
  /**
   * Builds a `array_type`.
   *
   * ```text
   * ‹type› ‹rank›
   * ```
   *
   * Required: `type`.
   * Optional: `rank`.
   */
  arrayType(input: Input.ArrayType): Built<"array_type">;
  /**
   * Builds a `arrow_expression_clause`.
   *
   * ```text
   * => expression
   * ```
   *
   * Required: `children`.
   */
  arrowExpressionClause(
    input: Input.ArrowExpressionClause | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"arrow_expression_clause">;
  /**
   * Builds a `as_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  asExpression(input: Input.AsExpression): Built<"as_expression">;
  /**
   * Builds a `assignment_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  assignmentExpression(input: Input.AssignmentExpression): Built<"assignment_expression">;
  /**
   * Builds a `attribute`.
   *
   * ```text
   * ‹name› [attribute_argument_list]
   * ```
   *
   * Required: `name`.
   * Optional: `children`.
   */
  attribute(input: Input.Attribute): Built<"attribute">;
  /**
   * Builds a `attribute_argument`.
   *
   * ```text
   * [identifier (: | =)] expression
   * ```
   *
   * Required: `children`.
   */
  attributeArgument(
    input: Input.AttributeArgument | (Child<Kind.Expression | "identifier"> | Leaf | string)[],
  ): Built<"attribute_argument">;
  /**
   * Builds a `attribute_argument_list`.
   *
   * ```text
   * ( [attribute_argument [, attribute_argument…]] )
   * ```
   *
   * Optional: `children`.
   */
  attributeArgumentList(
    input?: Input.AttributeArgumentList | Child<"attribute_argument">[],
  ): Built<"attribute_argument_list">;
  /**
   * Builds a `attribute_list`.
   *
   * ```text
   * [ [attribute_target_specifier] attribute [, attribute…] [,] ]
   * ```
   *
   * Required: `children`.
   */
  attributeList(
    input:
      | Input.AttributeList
      | (Child<"attribute" | "attribute_target_specifier"> | Leaf | string)[],
  ): Built<"attribute_list">;
  /**
   * A `attribute_target_specifier`, from its text.
   *
   * ```text
   * (field | event | method | param | property | return | type) :
   * ```
   */
  attributeTargetSpecifier(text?: string): Built<"attribute_target_specifier">;
  /**
   * Builds a `await_expression`.
   *
   * ```text
   * await expression
   * ```
   *
   * Required: `children`.
   */
  awaitExpression(
    input: Input.AwaitExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"await_expression">;
  /**
   * Builds a `base_list`.
   *
   * ```text
   * : type [argument_list] [, type [argument_list]…]
   * ```
   *
   * Optional: `children`.
   */
  baseList(
    input?:
      | Input.BaseList
      | (Child<"argument_list" | "primary_constructor_base_type" | Kind.Type> | Leaf | string)[],
  ): Built<"base_list">;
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
   * { [statement…] }
   * ```
   *
   * Optional: `children`.
   */
  block(input?: Input.Block | (Child<Kind.Statement> | Leaf | string)[]): Built<"block">;
  /**
   * A `boolean_literal`, from its text.
   *
   * ```text
   * (true | false)
   * ```
   */
  booleanLiteral(text?: string): Built<"boolean_literal">;
  /**
   * Builds a `bracketed_argument_list`.
   *
   * ```text
   * [ argument [, argument…] [,] ]
   * ```
   *
   * Required: `children`.
   */
  bracketedArgumentList(
    input: Input.BracketedArgumentList | Child<"argument">[],
  ): Built<"bracketed_argument_list">;
  /**
   * Builds a `bracketed_parameter_list`.
   *
   * ```text
   * [ [(parameter | [attribute_list…] params ‹type› ‹name›) [, (parameter | [attribute_list…] params ‹type› ‹name›)…]] ]
   * ```
   *
   * Optional: `name`, `type`, `children`.
   */
  bracketedParameterList(
    input?: Input.BracketedParameterList | Child<"attribute_list" | "parameter">[],
  ): Built<"bracketed_parameter_list">;
  /**
   * A `break_statement`, from its text.
   *
   * ```text
   * break ;
   * ```
   */
  breakStatement(text?: string): Built<"break_statement">;
  /**
   * Builds a `calling_convention`.
   *
   * ```text
   * (managed | unmanaged [[ (Cdecl | Stdcall | Thiscall | Fastcall | identifier) [, (Cdecl | Stdcall | Thiscall | Fastcall | identifier)…] ]])
   * ```
   *
   * Optional: `children`.
   * Keywords: `Cdecl`, `Fastcall`, `Stdcall`, `Thiscall`, `managed`, `unmanaged`.
   */
  callingConvention(
    input?: Input.CallingConvention | (Child<"identifier"> | Leaf | string)[],
  ): Built<"calling_convention">;
  /**
   * Builds a `cast_expression`.
   *
   * ```text
   * ( ‹type› ) ‹value›
   * ```
   *
   * Required: `type`, `value`.
   */
  castExpression(input: Input.CastExpression): Built<"cast_expression">;
  /**
   * Builds a `catch_clause`.
   *
   * ```text
   * catch [catch_declaration] [catch_filter_clause] ‹body›
   * ```
   *
   * Optional: `body`, `children`.
   */
  catchClause(
    input?: Input.CatchClause | Child<"catch_declaration" | "catch_filter_clause">[],
  ): Built<"catch_clause">;
  /**
   * Builds a `catch_declaration`.
   *
   * ```text
   * ( ‹type› [‹name›] )
   * ```
   *
   * Required: `type`.
   * Optional: `name`.
   */
  catchDeclaration(input: Input.CatchDeclaration): Built<"catch_declaration">;
  /**
   * Builds a `catch_filter_clause`.
   *
   * ```text
   * when ( expression )
   * ```
   *
   * Required: `children`.
   */
  catchFilterClause(
    input: Input.CatchFilterClause | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"catch_filter_clause">;
  /**
   * Builds a `character_literal`.
   *
   * ```text
   * ' (character_literal_content | escape_sequence) '
   * ```
   *
   * Required: `children`.
   */
  characterLiteral(
    input:
      | Input.CharacterLiteral
      | (Child<"character_literal_content" | "escape_sequence"> | Leaf | string)[],
  ): Built<"character_literal">;
  /**
   * Builds a `checked_expression`.
   *
   * ```text
   * (checked | unchecked) ( expression )
   * ```
   *
   * Required: `children`.
   * Keywords: `checked`, `unchecked`.
   */
  checkedExpression(
    input: Input.CheckedExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"checked_expression">;
  /**
   * Builds a `checked_statement`.
   *
   * ```text
   * (checked | unchecked) block
   * ```
   *
   * Optional: `children`.
   * Keywords: `checked`, `unchecked`.
   */
  checkedStatement(input?: Input.CheckedStatement | Child<"block">[]): Built<"checked_statement">;
  /**
   * Builds a `class_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] class ‹name› [type_parameter_list] [parameter_list] [base_list] [type_parameter_constraints_clause…] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   */
  classDeclaration(input: Input.ClassDeclaration): Built<"class_declaration">;
  /**
   * Builds a `compilation_unit`.
   *
   * ```text
   * [shebang_directive] [((extern_alias_directive | using_directive | global_attribute | preproc_if | (namespace_declaration | type_declaration…
   * ```
   *
   * Optional: `children`.
   */
  compilationUnit(
    input?:
      | Input.CompilationUnit
      | (
          | Child<
              | "extern_alias_directive"
              | "file_scoped_namespace_declaration"
              | "global_attribute"
              | "global_statement"
              | "namespace_declaration"
              | "preproc_if"
              | "shebang_directive"
              | Kind.TypeDeclaration
              | "using_directive"
            >
          | Leaf
          | string
        )[],
  ): Built<"compilation_unit">;
  /**
   * Builds a `conditional_access_expression`.
   *
   * ```text
   * ‹condition› ? (member_binding_expression | element_binding_expression)
   * ```
   *
   * Required: `condition`, `children`.
   */
  conditionalAccessExpression(
    input: Input.ConditionalAccessExpression,
  ): Built<"conditional_access_expression">;
  /**
   * Builds a `conditional_expression`.
   *
   * ```text
   * ‹condition› ? ‹consequence› : ‹alternative›
   * ```
   *
   * Required: `alternative`, `condition`, `consequence`.
   */
  conditionalExpression(input: Input.ConditionalExpression): Built<"conditional_expression">;
  /**
   * Builds a `constant_pattern`.
   *
   * ```text
   * (binary_expression | default_expression | interpolated_string_expression | parenthesized_expression | postfix_unary_expression | prefix_una…
   * ```
   *
   * Required: `children`.
   */
  constantPattern(
    input:
      | Input.ConstantPattern
      | (
          | Child<
              | "binary_expression"
              | "cast_expression"
              | "default_expression"
              | "generic_name"
              | "identifier"
              | "interpolated_string_expression"
              | "invocation_expression"
              | Kind.Literal
              | "member_access_expression"
              | "parenthesized_expression"
              | "boolean_literal"
              | "character_literal"
              | "integer_literal"
              | Kind.LvalueExpression
              | Kind.NonLvalueExpression
              | "unary_expression"
              | "postfix_unary_expression"
              | "prefix_unary_expression"
              | "sizeof_expression"
              | "tuple_expression"
              | "typeof_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"constant_pattern">;
  /**
   * A `constructor_constraint`, from its text.
   *
   * ```text
   * new ( )
   * ```
   */
  constructorConstraint(text?: string): Built<"constructor_constraint">;
  /**
   * Builds a `constructor_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹name› ‹parameters› [constructor_initializer] (‹body› | ‹body› ; | ;)
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`, `children`.
   */
  constructorDeclaration(input: Input.ConstructorDeclaration): Built<"constructor_declaration">;
  /**
   * Builds a `constructor_initializer`.
   *
   * ```text
   * : (base | this) argument_list
   * ```
   *
   * Optional: `children`.
   * Keywords: `base`, `this`.
   */
  constructorInitializer(
    input?: Input.ConstructorInitializer | Child<"argument_list">[],
  ): Built<"constructor_initializer">;
  /**
   * A `continue_statement`, from its text.
   *
   * ```text
   * continue ;
   * ```
   */
  continueStatement(text?: string): Built<"continue_statement">;
  /**
   * Builds a `conversion_operator_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] (implicit | explicit) [explicit_interface_specifier] operator [checked] ‹type› ‹parameters› (‹body› | ‹body› …
   * ```
   *
   * Required: `type`.
   * Optional: `body`, `parameters`, `children`.
   * Keywords: `checked`, `explicit`, `implicit`.
   */
  conversionOperatorDeclaration(
    input: Input.ConversionOperatorDeclaration,
  ): Built<"conversion_operator_declaration">;
  /**
   * Builds a `declaration_expression`.
   *
   * ```text
   * ‹type› ‹name›
   * ```
   *
   * Required: `name`, `type`.
   */
  declarationExpression(input: Input.DeclarationExpression): Built<"declaration_expression">;
  /**
   * Builds a `declaration_list`.
   *
   * ```text
   * { [declaration…] }
   * ```
   *
   * Optional: `children`.
   */
  declarationList(
    input?: Input.DeclarationList | Child<Kind.Declaration>[],
  ): Built<"declaration_list">;
  /**
   * Builds a `declaration_pattern`.
   *
   * ```text
   * ‹type› (discard | parenthesized_variable_designation | ‹name›)
   * ```
   *
   * Required: `type`.
   * Optional: `name`, `children`.
   */
  declarationPattern(input: Input.DeclarationPattern): Built<"declaration_pattern">;
  /**
   * Builds a `default_expression`.
   *
   * ```text
   * default [ ‹type› ]
   * ```
   *
   * Optional: `type`.
   */
  defaultExpression(input?: Input.DefaultExpression): Built<"default_expression">;
  /**
   * Builds a `delegate_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] delegate ‹type› ‹name› [‹typeParameters›] ‹parameters› [type_parameter_constraints_clause…] ;
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `parameters`, `typeParameters`, `children`.
   */
  delegateDeclaration(input: Input.DelegateDeclaration): Built<"delegate_declaration">;
  /**
   * Builds a `destructor_declaration`.
   *
   * ```text
   * [attribute_list…] [extern] ~ ‹name› ‹parameters› (‹body› | ‹body› ; | ;)
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`, `children`.
   * Keywords: `extern`.
   */
  destructorDeclaration(input: Input.DestructorDeclaration): Built<"destructor_declaration">;
  /**
   * Builds a `do_statement`.
   *
   * ```text
   * do ‹body› while ( ‹condition› ) ;
   * ```
   *
   * Required: `body`, `condition`.
   */
  doStatement(input: Input.DoStatement): Built<"do_statement">;
  /**
   * Builds a `element_access_expression`.
   *
   * ```text
   * ‹expression› ‹subscript›
   * ```
   *
   * Required: `expression`, `subscript`.
   */
  elementAccessExpression(input: Input.ElementAccessExpression): Built<"element_access_expression">;
  /**
   * Builds a `element_binding_expression`.
   *
   * ```text
   * bracketed_argument_list
   * ```
   *
   * Required: `children`.
   */
  elementBindingExpression(
    input: Input.ElementBindingExpression | Child<"argument">[],
  ): Built<"element_binding_expression">;
  /**
   * A `empty_statement`, from its text.
   *
   * ```text
   * ;
   * ```
   */
  emptyStatement(text?: string): Built<"empty_statement">;
  /**
   * Builds a `enum_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] enum ‹name› [base_list] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   */
  enumDeclaration(input: Input.EnumDeclaration): Built<"enum_declaration">;
  /**
   * Builds a `enum_member_declaration`.
   *
   * ```text
   * [attribute_list…] ‹name› [= ‹value›]
   * ```
   *
   * Required: `name`.
   * Optional: `value`, `children`.
   */
  enumMemberDeclaration(input: Input.EnumMemberDeclaration): Built<"enum_member_declaration">;
  /**
   * Builds a `enum_member_declaration_list`.
   *
   * ```text
   * { [(enum_member_declaration | preproc_if) [, (enum_member_declaration | preproc_if)…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  enumMemberDeclarationList(
    input?: Input.EnumMemberDeclarationList | Child<"enum_member_declaration" | "preproc_if">[],
  ): Built<"enum_member_declaration_list">;
  /**
   * Builds a `event_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] event ‹type› [explicit_interface_specifier] ‹name› (‹accessors› | ;)
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `accessors`, `children`.
   */
  eventDeclaration(input: Input.EventDeclaration): Built<"event_declaration">;
  /**
   * Builds a `event_field_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] event variable_declaration ;
   * ```
   *
   * Required: `children`.
   */
  eventFieldDeclaration(
    input:
      | Input.EventFieldDeclaration
      | (Child<"attribute_list" | "modifier" | "variable_declaration"> | Leaf | string)[],
  ): Built<"event_field_declaration">;
  /**
   * Builds a `explicit_interface_specifier`.
   *
   * ```text
   * (alias_qualified_name | qualified_name | (identifier | generic_name)) .
   * ```
   *
   * Required: `children`.
   */
  explicitInterfaceSpecifier(
    input:
      | Input.ExplicitInterfaceSpecifier
      | (
          | Child<"alias_qualified_name" | "generic_name" | "identifier" | "qualified_name">
          | Leaf
          | string
        )[],
  ): Built<"explicit_interface_specifier">;
  /**
   * Builds a `expression_statement`.
   *
   * ```text
   * (assignment_expression | invocation_expression | postfix_unary_expression | prefix_unary_expression | await_expression | object_creation_ex…
   * ```
   *
   * Required: `children`.
   */
  expressionStatement(
    input:
      | Input.ExpressionStatement
      | (
          | Child<
              | "assignment_expression"
              | "await_expression"
              | "invocation_expression"
              | "object_creation_expression"
              | "parenthesized_expression"
              | "boolean_literal"
              | "character_literal"
              | "integer_literal"
              | Kind.LvalueExpression
              | Kind.NonLvalueExpression
              | "unary_expression"
              | "postfix_unary_expression"
              | "prefix_unary_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"expression_statement">;
  /**
   * Builds a `extern_alias_directive`.
   *
   * ```text
   * extern alias ‹name› ;
   * ```
   *
   * Required: `name`.
   */
  externAliasDirective(input: Input.ExternAliasDirective): Built<"extern_alias_directive">;
  /**
   * Builds a `field_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] variable_declaration ;
   * ```
   *
   * Required: `children`.
   */
  fieldDeclaration(
    input:
      | Input.FieldDeclaration
      | (Child<"attribute_list" | "modifier" | "variable_declaration"> | Leaf | string)[],
  ): Built<"field_declaration">;
  /**
   * Builds a `file_scoped_namespace_declaration`.
   *
   * ```text
   * namespace ‹name› ;
   * ```
   *
   * Required: `name`.
   */
  fileScopedNamespaceDeclaration(
    input: Input.FileScopedNamespaceDeclaration,
  ): Built<"file_scoped_namespace_declaration">;
  /**
   * Builds a `finally_clause`.
   *
   * ```text
   * finally block
   * ```
   *
   * Optional: `children`.
   */
  finallyClause(input?: Input.FinallyClause | Child<"block">[]): Built<"finally_clause">;
  /**
   * Builds a `fixed_statement`.
   *
   * ```text
   * fixed ( variable_declaration ) statement
   * ```
   *
   * Required: `children`.
   */
  fixedStatement(
    input:
      | Input.FixedStatement
      | (Child<Kind.Statement | "variable_declaration"> | Leaf | string)[],
  ): Built<"fixed_statement">;
  /**
   * Builds a `for_statement`.
   *
   * ```text
   * for ( [‹initializer›] ; [‹condition›] ; [‹update›] ) ‹body›
   * ```
   *
   * Required: `body`.
   * Optional: `condition`, `initializer`, `update`.
   */
  forStatement(input: Input.ForStatement): Built<"for_statement">;
  /**
   * Builds a `foreach_statement`.
   *
   * ```text
   * [await] foreach ( (‹type› ‹left› | ‹left›) in ‹right› ) ‹body›
   * ```
   *
   * Required: `body`, `left`, `right`.
   * Optional: `type`.
   * Keywords: `await`.
   */
  foreachStatement(input: Input.ForeachStatement): Built<"foreach_statement">;
  /**
   * Builds a `from_clause`.
   *
   * ```text
   * from [‹type›] ‹name› in expression
   * ```
   *
   * Required: `name`, `children`.
   * Optional: `type`.
   */
  fromClause(input: Input.FromClause): Built<"from_clause">;
  /**
   * Builds a `function_pointer_parameter`.
   *
   * ```text
   * [ref | out | in] ‹type›
   * ```
   *
   * Required: `type`.
   * Keywords: `in`, `out`, `ref`.
   */
  functionPointerParameter(
    input: Input.FunctionPointerParameter,
  ): Built<"function_pointer_parameter">;
  /**
   * Builds a `function_pointer_type`.
   *
   * ```text
   * delegate * [calling_convention] < [function_pointer_parameter ,…] ‹returns› >
   * ```
   *
   * Required: `returns`.
   * Optional: `children`.
   */
  functionPointerType(input: Input.FunctionPointerType): Built<"function_pointer_type">;
  /**
   * Builds a `generic_name`.
   *
   * ```text
   * identifier type_argument_list
   * ```
   *
   * Optional: `children`.
   */
  genericName(
    input?: Input.GenericName | (Child<"identifier" | "type_argument_list"> | Leaf | string)[],
  ): Built<"generic_name">;
  /**
   * Builds a `global_attribute`.
   *
   * ```text
   * [ (assembly | module) : attribute [, attribute…] [,] ]
   * ```
   *
   * Required: `children`.
   * Keywords: `assembly`, `module`.
   */
  globalAttribute(input: Input.GlobalAttribute | Child<"attribute">[]): Built<"global_attribute">;
  /**
   * Builds a `global_statement`.
   *
   * ```text
   * statement
   * ```
   *
   * Required: `children`.
   */
  globalStatement(
    input: Input.GlobalStatement | (Child<Kind.Statement> | Leaf | string)[],
  ): Built<"global_statement">;
  /**
   * Builds a `goto_statement`.
   *
   * ```text
   * goto [case | default] [expression] ;
   * ```
   *
   * Optional: `children`.
   * Keywords: `case`, `default`.
   */
  gotoStatement(
    input?: Input.GotoStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"goto_statement">;
  /**
   * Builds a `group_clause`.
   *
   * ```text
   * group expression by expression
   * ```
   *
   * Required: `children`.
   */
  groupClause(
    input: Input.GroupClause | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"group_clause">;
  /**
   * A `identifier`, from its text.
   *
   * ```text
   * ([@] ‹text› | (alias | ascending | by | descending | equals | file | from | global | group | into | join | let | notnull | on | orderby | s…
   * ```
   */
  identifier(text?: string): Built<"identifier">;
  /**
   * Builds a `if_statement`.
   *
   * ```text
   * if ( ‹condition› ) ‹consequence› [else ‹alternative›]
   * ```
   *
   * Required: `condition`, `consequence`.
   * Optional: `alternative`.
   */
  ifStatement(input: Input.IfStatement): Built<"if_statement">;
  /**
   * Builds a `implicit_array_creation_expression`.
   *
   * ```text
   * new [ [,…] ] initializer_expression
   * ```
   *
   * Optional: `children`.
   */
  implicitArrayCreationExpression(
    input?: Input.ImplicitArrayCreationExpression | Child<"initializer_expression">[],
  ): Built<"implicit_array_creation_expression">;
  /**
   * Builds a `implicit_object_creation_expression`.
   *
   * ```text
   * new argument_list [initializer_expression]
   * ```
   *
   * Optional: `children`.
   */
  implicitObjectCreationExpression(
    input?:
      | Input.ImplicitObjectCreationExpression
      | Child<"argument_list" | "initializer_expression">[],
  ): Built<"implicit_object_creation_expression">;
  /**
   * A `implicit_parameter`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  implicitParameter(text?: string): Built<"implicit_parameter">;
  /**
   * Builds a `implicit_stackalloc_expression`.
   *
   * ```text
   * stackalloc [ ] initializer_expression
   * ```
   *
   * Optional: `children`.
   */
  implicitStackallocExpression(
    input?: Input.ImplicitStackallocExpression | Child<"initializer_expression">[],
  ): Built<"implicit_stackalloc_expression">;
  /**
   * A `implicit_type`, from its text.
   *
   * ```text
   * var
   * ```
   */
  implicitType(text?: string): Built<"implicit_type">;
  /**
   * Builds a `indexer_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹type› [explicit_interface_specifier] this ‹parameters› (‹accessors› | ‹value› ;)
   * ```
   *
   * Required: `type`.
   * Optional: `accessors`, `parameters`, `value`, `children`.
   */
  indexerDeclaration(input: Input.IndexerDeclaration): Built<"indexer_declaration">;
  /**
   * Builds a `initializer_expression`.
   *
   * ```text
   * { [expression [, expression…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  initializerExpression(
    input?: Input.InitializerExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"initializer_expression">;
  /**
   * Builds a `interface_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] interface ‹name› [‹typeParameters›] [base_list] [type_parameter_constraints_clause…] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `typeParameters`, `children`.
   */
  interfaceDeclaration(input: Input.InterfaceDeclaration): Built<"interface_declaration">;
  /**
   * Builds a `interpolated_string_expression`.
   *
   * ```text
   * (interpolation_start " [(string_content | escape_sequence | interpolation)…] " | interpolation_start " [(string_content | interpolation)…] …
   * ```
   *
   * Required: `children`.
   */
  interpolatedStringExpression(
    input:
      | Input.InterpolatedStringExpression
      | (
          | Child<
              | "escape_sequence"
              | "interpolation"
              | "interpolation_quote"
              | "interpolation_start"
              | "string_content"
            >
          | Leaf
          | string
        )[],
  ): Built<"interpolated_string_expression">;
  /**
   * Builds a `interpolation`.
   *
   * ```text
   * interpolation_brace expression [interpolation_alignment_clause] [interpolation_format_clause] interpolation_brace
   * ```
   *
   * Required: `children`.
   */
  interpolation(
    input:
      | Input.Interpolation
      | (
          | Child<
              | Kind.Expression
              | "interpolation_alignment_clause"
              | "interpolation_brace"
              | "interpolation_format_clause"
            >
          | Leaf
          | string
        )[],
  ): Built<"interpolation">;
  /**
   * Builds a `interpolation_alignment_clause`.
   *
   * ```text
   * , expression
   * ```
   *
   * Required: `children`.
   */
  interpolationAlignmentClause(
    input: Input.InterpolationAlignmentClause | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"interpolation_alignment_clause">;
  /**
   * A `interpolation_format_clause`, from its text.
   *
   * ```text
   * : ‹text›
   * ```
   */
  interpolationFormatClause(text?: string): Built<"interpolation_format_clause">;
  /**
   * Builds a `invocation_expression`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   *
   * Required: `function`.
   * Optional: `arguments`.
   */
  invocationExpression(input: Input.InvocationExpression): Built<"invocation_expression">;
  /**
   * Builds a `is_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  isExpression(input: Input.IsExpression): Built<"is_expression">;
  /**
   * Builds a `is_pattern_expression`.
   *
   * ```text
   * ‹expression› is ‹pattern›
   * ```
   *
   * Required: `expression`, `pattern`.
   */
  isPatternExpression(input: Input.IsPatternExpression): Built<"is_pattern_expression">;
  /**
   * Builds a `join_clause`.
   *
   * ```text
   * join [‹type›] identifier in expression on expression equals expression [join_into_clause]
   * ```
   *
   * Required: `children`.
   * Optional: `type`.
   */
  joinClause(
    input:
      | Input.JoinClause
      | (Child<Kind.Expression | "identifier" | "join_into_clause"> | Leaf | string)[],
  ): Built<"join_clause">;
  /**
   * Builds a `join_into_clause`.
   *
   * ```text
   * into identifier
   * ```
   *
   * Required: `children`.
   */
  joinIntoClause(
    input: Input.JoinIntoClause | (Child<"identifier"> | Leaf | string)[],
  ): Built<"join_into_clause">;
  /**
   * Builds a `labeled_statement`.
   *
   * ```text
   * identifier : statement
   * ```
   *
   * Required: `children`.
   */
  labeledStatement(
    input: Input.LabeledStatement | (Child<"identifier" | Kind.Statement> | Leaf | string)[],
  ): Built<"labeled_statement">;
  /**
   * Builds a `lambda_expression`.
   *
   * ```text
   * [attribute_list…] [modifier…] [‹type›] ‹parameters› => ‹body›
   * ```
   *
   * Optional: `body`, `parameters`, `type`, `children`.
   */
  lambdaExpression(
    input?: Input.LambdaExpression | (Child<"attribute_list" | "modifier"> | Leaf | string)[],
  ): Built<"lambda_expression">;
  /**
   * Builds a `let_clause`.
   *
   * ```text
   * let identifier = expression
   * ```
   *
   * Required: `children`.
   */
  letClause(
    input: Input.LetClause | (Child<Kind.Expression | "identifier"> | Leaf | string)[],
  ): Built<"let_clause">;
  /**
   * Builds a `list_pattern`.
   *
   * ```text
   * [ [(pattern | ..) [, (pattern | ..)…] [,]] ]
   * ```
   *
   * Optional: `children`.
   */
  listPattern(
    input?: Input.ListPattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"list_pattern">;
  /**
   * Builds a `local_declaration_statement`.
   *
   * ```text
   * [await] [using] [modifier…] variable_declaration ;
   * ```
   *
   * Required: `children`.
   * Keywords: `await`, `using`.
   */
  localDeclarationStatement(
    input:
      | Input.LocalDeclarationStatement
      | (Child<"modifier" | "variable_declaration"> | Leaf | string)[],
  ): Built<"local_declaration_statement">;
  /**
   * Builds a `local_function_statement`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹type› ‹name› [‹typeParameters›] ‹parameters› [type_parameter_constraints_clause…] (‹body› | ‹body› ; | ;)
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `body`, `parameters`, `typeParameters`, `children`.
   */
  localFunctionStatement(input: Input.LocalFunctionStatement): Built<"local_function_statement">;
  /**
   * Builds a `lock_statement`.
   *
   * ```text
   * lock ( expression ) statement
   * ```
   *
   * Required: `children`.
   */
  lockStatement(
    input: Input.LockStatement | (Child<Kind.Expression | Kind.Statement> | Leaf | string)[],
  ): Built<"lock_statement">;
  /**
   * Builds a `makeref_expression`.
   *
   * ```text
   * __makeref ( expression )
   * ```
   *
   * Required: `children`.
   */
  makerefExpression(
    input: Input.MakerefExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"makeref_expression">;
  /**
   * Builds a `member_access_expression`.
   *
   * ```text
   * ‹expression› (. | ->) ‹name›
   * ```
   *
   * Required: `expression`, `name`.
   */
  memberAccessExpression(input: Input.MemberAccessExpression): Built<"member_access_expression">;
  /**
   * Builds a `member_binding_expression`.
   *
   * ```text
   * . ‹name›
   * ```
   *
   * Required: `name`.
   */
  memberBindingExpression(input: Input.MemberBindingExpression): Built<"member_binding_expression">;
  /**
   * Builds a `method_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹returns› [explicit_interface_specifier] ‹name› [‹typeParameters›] ‹parameters› [type_parameter_constraints_c…
   * ```
   *
   * Required: `name`, `returns`.
   * Optional: `body`, `parameters`, `typeParameters`, `children`.
   */
  methodDeclaration(input: Input.MethodDeclaration): Built<"method_declaration">;
  /**
   * A `modifier`, from its text.
   *
   * ```text
   * (abstract | async | const | extern | file | fixed | internal | new | override | partial | private | protected | public | readonly | require…
   * ```
   */
  modifier(text?: string): Built<"modifier">;
  /**
   * Builds a `namespace_declaration`.
   *
   * ```text
   * namespace ‹name› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`.
   */
  namespaceDeclaration(input: Input.NamespaceDeclaration): Built<"namespace_declaration">;
  /**
   * Builds a `negated_pattern`.
   *
   * ```text
   * not pattern
   * ```
   *
   * Required: `children`.
   */
  negatedPattern(
    input: Input.NegatedPattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"negated_pattern">;
  /**
   * Builds a `nullable_type`.
   *
   * ```text
   * ‹type› ?
   * ```
   *
   * Required: `type`.
   */
  nullableType(input: Input.NullableType): Built<"nullable_type">;
  /**
   * Builds a `object_creation_expression`.
   *
   * ```text
   * new ‹type› [‹arguments›] [‹initializer›]
   * ```
   *
   * Required: `type`.
   * Optional: `arguments`, `initializer`.
   */
  objectCreationExpression(
    input: Input.ObjectCreationExpression,
  ): Built<"object_creation_expression">;
  /**
   * Builds a `operator_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹type› [explicit_interface_specifier] operator [checked] ‹operator› ‹parameters› (‹body› | ‹body› ; | ;)
   * ```
   *
   * Required: `operator`, `type`.
   * Optional: `body`, `parameters`, `children`.
   * Keywords: `checked`.
   */
  operatorDeclaration(input: Input.OperatorDeclaration): Built<"operator_declaration">;
  /**
   * Builds a `or_pattern`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  orPattern(input: Input.OrPattern): Built<"or_pattern">;
  /**
   * Builds a `order_by_clause`.
   *
   * ```text
   * orderby expression [ascending | descending] [, expression [ascending | descending]…]
   * ```
   *
   * Required: `children`.
   * Keywords: `ascending`, `descending`.
   */
  orderByClause(
    input: Input.OrderByClause | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"order_by_clause">;
  /**
   * Builds a `parameter`.
   *
   * ```text
   * [attribute_list…] [[modifier…] ‹type›] ‹name› [= expression]
   * ```
   *
   * Required: `name`.
   * Optional: `type`, `children`.
   */
  parameter(input: Input.Parameter): Built<"parameter">;
  /**
   * Builds a `parameter_list`.
   *
   * ```text
   * ( [(parameter | [attribute_list…] params ‹type› ‹name›) [, (parameter | [attribute_list…] params ‹type› ‹name›)…]] )
   * ```
   *
   * Optional: `name`, `type`, `children`.
   */
  parameterList(
    input?: Input.ParameterList | Child<"attribute_list" | "parameter">[],
  ): Built<"parameter_list">;
  /**
   * Builds a `parenthesized_expression`.
   *
   * ```text
   * ( non_lvalue_expression )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedExpression(
    input:
      | Input.ParenthesizedExpression
      | (
          | Child<
              | "boolean_literal"
              | "character_literal"
              | "integer_literal"
              | Kind.LvalueExpression
              | Kind.NonLvalueExpression
              | "unary_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"parenthesized_expression">;
  /**
   * Builds a `parenthesized_pattern`.
   *
   * ```text
   * ( pattern )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedPattern(
    input: Input.ParenthesizedPattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"parenthesized_pattern">;
  /**
   * Builds a `parenthesized_variable_designation`.
   *
   * ```text
   * ( [(discard | parenthesized_variable_designation | ‹name›) [, (discard | parenthesized_variable_designation | ‹name›)…]] )
   * ```
   *
   * Optional: `name`, `children`.
   */
  parenthesizedVariableDesignation(
    input?:
      | Input.ParenthesizedVariableDesignation
      | (Child<"discard" | "parenthesized_variable_designation" | "identifier"> | Leaf | string)[],
  ): Built<"parenthesized_variable_designation">;
  /**
   * Builds a `pointer_type`.
   *
   * ```text
   * ‹type› *
   * ```
   *
   * Required: `type`.
   */
  pointerType(input: Input.PointerType): Built<"pointer_type">;
  /**
   * Builds a `positional_pattern_clause`.
   *
   * ```text
   * ( [subpattern , subpattern…] )
   * ```
   *
   * Optional: `children`.
   */
  positionalPatternClause(
    input?: Input.PositionalPatternClause | Child<"subpattern">[],
  ): Built<"positional_pattern_clause">;
  /**
   * Builds a `postfix_unary_expression`.
   *
   * ```text
   * (expression ++ | expression -- | expression !)
   * ```
   *
   * Required: `children`.
   * Keywords: `!`.
   */
  postfixUnaryExpression(
    input: Input.PostfixUnaryExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"postfix_unary_expression">;
  /**
   * Builds a `prefix_unary_expression`.
   *
   * ```text
   * (++ | -- | + | - | ! | ~ | & | ^) expression
   * ```
   *
   * Required: `children`.
   * Keywords: `!`.
   */
  prefixUnaryExpression(
    input: Input.PrefixUnaryExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"prefix_unary_expression">;
  /**
   * Builds a `preproc_define`.
   *
   * ```text
   * #define preproc_arg ‹text›
   * ```
   *
   * Required: `children`.
   */
  preprocDefine(
    input: Input.PreprocDefine | (Child<"preproc_arg"> | Leaf | string)[],
  ): Built<"preproc_define">;
  /**
   * Builds a `preproc_elif`.
   *
   * ```text
   * #elif ‹condition› ‹text› [declaration…] [‹alternative›]
   * ```
   *
   * Required: `condition`.
   * Optional: `alternative`, `children`.
   */
  preprocElif(input: Input.PreprocElif): Built<"preproc_elif">;
  /**
   * Builds a `preproc_else`.
   *
   * ```text
   * #else [declaration…]
   * ```
   *
   * Optional: `children`.
   */
  preprocElse(
    input?:
      | Input.PreprocElse
      | (
          | Child<
              | Kind.Declaration
              | "enum_member_declaration"
              | Kind.Expression
              | "extern_alias_directive"
              | "file_scoped_namespace_declaration"
              | "global_attribute"
              | Kind.Statement
              | Kind.TypeDeclaration
            >
          | Leaf
          | string
        )[],
  ): Built<"preproc_else">;
  /**
   * Builds a `preproc_endregion`.
   *
   * ```text
   * #endregion [‹content›] ‹text›
   * ```
   *
   * Optional: `content`.
   */
  preprocEndregion(input?: Input.PreprocEndregion): Built<"preproc_endregion">;
  /**
   * Builds a `preproc_error`.
   *
   * ```text
   * #error preproc_arg ‹text›
   * ```
   *
   * Required: `children`.
   */
  preprocError(
    input: Input.PreprocError | (Child<"preproc_arg"> | Leaf | string)[],
  ): Built<"preproc_error">;
  /**
   * Builds a `preproc_if`.
   *
   * ```text
   * #if ‹condition› ‹text› [declaration…] [‹alternative›] #endif
   * ```
   *
   * Required: `condition`.
   * Optional: `alternative`, `children`.
   */
  preprocIf(input: Input.PreprocIf): Built<"preproc_if">;
  /**
   * Builds a `preproc_line`.
   *
   * ```text
   * #line (default | hidden | integer_literal [string_literal] | ( integer_literal , integer_literal ) - ( integer_literal , integer_literal ) …
   * ```
   *
   * Optional: `children`.
   * Keywords: `default`, `hidden`.
   */
  preprocLine(
    input?: Input.PreprocLine | (Child<"integer_literal" | "string_literal"> | Leaf | string)[],
  ): Built<"preproc_line">;
  /**
   * A `preproc_nullable`, from its text.
   *
   * ```text
   * #nullable (enable | disable | restore) [annotations | warnings] ‹text›
   * ```
   */
  preprocNullable(text?: string): Built<"preproc_nullable">;
  /**
   * Builds a `preproc_pragma`.
   *
   * ```text
   * #pragma (warning (disable | restore) [(identifier | integer_literal) [, (identifier | integer_literal)…]] | checksum string_literal string_…
   * ```
   *
   * Optional: `children`.
   * Keywords: `disable`, `restore`, `warning`.
   */
  preprocPragma(
    input?:
      | Input.PreprocPragma
      | (Child<"identifier" | "integer_literal" | "string_literal"> | Leaf | string)[],
  ): Built<"preproc_pragma">;
  /**
   * Builds a `preproc_region`.
   *
   * ```text
   * #region [‹content›] ‹text›
   * ```
   *
   * Optional: `content`.
   */
  preprocRegion(input?: Input.PreprocRegion): Built<"preproc_region">;
  /**
   * Builds a `preproc_undef`.
   *
   * ```text
   * #undef preproc_arg ‹text›
   * ```
   *
   * Required: `children`.
   */
  preprocUndef(
    input: Input.PreprocUndef | (Child<"preproc_arg"> | Leaf | string)[],
  ): Built<"preproc_undef">;
  /**
   * Builds a `preproc_warning`.
   *
   * ```text
   * #warning preproc_arg ‹text›
   * ```
   *
   * Required: `children`.
   */
  preprocWarning(
    input: Input.PreprocWarning | (Child<"preproc_arg"> | Leaf | string)[],
  ): Built<"preproc_warning">;
  /**
   * Builds a `primary_constructor_base_type`.
   *
   * ```text
   * ‹type› argument_list
   * ```
   *
   * Required: `type`.
   * Optional: `children`.
   */
  primaryConstructorBaseType(
    input: Input.PrimaryConstructorBaseType,
  ): Built<"primary_constructor_base_type">;
  /**
   * Builds a `property_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] ‹type› [explicit_interface_specifier] ‹name› (‹accessors› [= ‹value› ;] | ‹value› ;)
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `accessors`, `value`, `children`.
   */
  propertyDeclaration(input: Input.PropertyDeclaration): Built<"property_declaration">;
  /**
   * Builds a `property_pattern_clause`.
   *
   * ```text
   * { [subpattern [, subpattern…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  propertyPatternClause(
    input?: Input.PropertyPatternClause | Child<"subpattern">[],
  ): Built<"property_pattern_clause">;
  /**
   * Builds a `qualified_name`.
   *
   * ```text
   * ‹qualifier› . ‹name›
   * ```
   *
   * Required: `name`, `qualifier`.
   */
  qualifiedName(input: Input.QualifiedName): Built<"qualified_name">;
  /**
   * Builds a `query_expression`.
   *
   * ```text
   * from_clause [(from_clause | join_clause | let_clause | order_by_clause | where_clause)…] (group_clause | select_clause) [into identifier [(…
   * ```
   *
   * Required: `children`.
   */
  queryExpression(
    input:
      | Input.QueryExpression
      | (
          | Child<
              | "from_clause"
              | "group_clause"
              | "identifier"
              | "join_clause"
              | "let_clause"
              | "order_by_clause"
              | "select_clause"
              | "where_clause"
            >
          | Leaf
          | string
        )[],
  ): Built<"query_expression">;
  /**
   * Builds a `range_expression`.
   *
   * ```text
   * [expression] .. [expression]
   * ```
   *
   * Optional: `children`.
   */
  rangeExpression(
    input?: Input.RangeExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"range_expression">;
  /**
   * Builds a `raw_string_literal`.
   *
   * ```text
   * [‹text›]
   * ```
   *
   * Required: `children`.
   */
  rawStringLiteral(
    input:
      | Input.RawStringLiteral
      | (Child<"raw_string_content" | "raw_string_end" | "raw_string_start"> | Leaf | string)[],
  ): Built<"raw_string_literal">;
  /**
   * Builds a `record_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] record [class | struct] ‹name› [type_parameter_list] [parameter_list] [base_list] [type_parameter_constraints…
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   * Keywords: `class`, `struct`.
   */
  recordDeclaration(input: Input.RecordDeclaration): Built<"record_declaration">;
  /**
   * Builds a `recursive_pattern`.
   *
   * ```text
   * [‹type›] (positional_pattern_clause [property_pattern_clause] | property_pattern_clause) [discard | parenthesized_variable_designation | ‹n…
   * ```
   *
   * Optional: `name`, `type`, `children`.
   */
  recursivePattern(
    input?:
      | Input.RecursivePattern
      | (
          | Child<
              | "discard"
              | "parenthesized_variable_designation"
              | "identifier"
              | "positional_pattern_clause"
              | "property_pattern_clause"
            >
          | Leaf
          | string
        )[],
  ): Built<"recursive_pattern">;
  /**
   * Builds a `ref_expression`.
   *
   * ```text
   * ref expression
   * ```
   *
   * Required: `children`.
   */
  refExpression(
    input: Input.RefExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"ref_expression">;
  /**
   * Builds a `ref_type`.
   *
   * ```text
   * ref [readonly] ‹type›
   * ```
   *
   * Required: `type`.
   * Keywords: `readonly`.
   */
  refType(input: Input.RefType): Built<"ref_type">;
  /**
   * Builds a `reftype_expression`.
   *
   * ```text
   * __reftype ( expression )
   * ```
   *
   * Required: `children`.
   */
  reftypeExpression(
    input: Input.ReftypeExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"reftype_expression">;
  /**
   * Builds a `refvalue_expression`.
   *
   * ```text
   * __refvalue ( ‹value› , ‹type› )
   * ```
   *
   * Required: `type`, `value`.
   */
  refvalueExpression(input: Input.RefvalueExpression): Built<"refvalue_expression">;
  /**
   * Builds a `relational_pattern`.
   *
   * ```text
   * (< expression | <= expression | > expression | >= expression)
   * ```
   *
   * Required: `children`.
   */
  relationalPattern(
    input: Input.RelationalPattern | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"relational_pattern">;
  /**
   * Builds a `return_statement`.
   *
   * ```text
   * return [expression] ;
   * ```
   *
   * Optional: `children`.
   */
  returnStatement(
    input?: Input.ReturnStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"return_statement">;
  /**
   * Builds a `scoped_type`.
   *
   * ```text
   * scoped ‹type›
   * ```
   *
   * Required: `type`.
   */
  scopedType(input: Input.ScopedType): Built<"scoped_type">;
  /**
   * Builds a `select_clause`.
   *
   * ```text
   * select expression
   * ```
   *
   * Required: `children`.
   */
  selectClause(
    input: Input.SelectClause | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"select_clause">;
  /**
   * Builds a `sizeof_expression`.
   *
   * ```text
   * sizeof ( ‹type› )
   * ```
   *
   * Required: `type`.
   */
  sizeofExpression(input: Input.SizeofExpression): Built<"sizeof_expression">;
  /**
   * Builds a `stackalloc_expression`.
   *
   * ```text
   * stackalloc ‹type› [initializer_expression]
   * ```
   *
   * Required: `type`.
   * Optional: `children`.
   */
  stackallocExpression(input: Input.StackallocExpression): Built<"stackalloc_expression">;
  /**
   * Builds a `string_literal`.
   *
   * ```text
   * " [(string_literal_content | escape_sequence)…] " [string_literal_encoding]
   * ```
   *
   * Optional: `children`.
   */
  stringLiteral(
    input?:
      | Input.StringLiteral
      | (
          | Child<"escape_sequence" | "string_literal_content" | "string_literal_encoding">
          | Leaf
          | string
        )[],
  ): Built<"string_literal">;
  /**
   * A `string_literal_content`, from its text.
   *
   * ```text
   * (‹text› | \ ‹text›)
   * ```
   */
  stringLiteralContent(text?: string): Built<"string_literal_content">;
  /**
   * Builds a `struct_declaration`.
   *
   * ```text
   * [attribute_list…] [modifier…] [ref] struct ‹name› [type_parameter_list] [parameter_list] [base_list] [type_parameter_constraints_clause…] ‹…
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   * Keywords: `ref`.
   */
  structDeclaration(input: Input.StructDeclaration): Built<"struct_declaration">;
  /**
   * Builds a `subpattern`.
   *
   * ```text
   * [expression :] pattern
   * ```
   *
   * Required: `children`.
   */
  subpattern(
    input: Input.Subpattern | (Child<Kind.Expression | Kind.Pattern> | Leaf | string)[],
  ): Built<"subpattern">;
  /**
   * Builds a `switch_body`.
   *
   * ```text
   * { [switch_section…] }
   * ```
   *
   * Optional: `children`.
   */
  switchBody(input?: Input.SwitchBody | Child<"switch_section">[]): Built<"switch_body">;
  /**
   * Builds a `switch_expression`.
   *
   * ```text
   * expression switch { [switch_expression_arm [, switch_expression_arm…]] [,] }
   * ```
   *
   * Required: `children`.
   */
  switchExpression(
    input:
      | Input.SwitchExpression
      | (Child<Kind.Expression | "switch_expression_arm"> | Leaf | string)[],
  ): Built<"switch_expression">;
  /**
   * Builds a `switch_expression_arm`.
   *
   * ```text
   * pattern [when_clause] => expression
   * ```
   *
   * Required: `children`.
   */
  switchExpressionArm(
    input:
      | Input.SwitchExpressionArm
      | (Child<Kind.Expression | Kind.Pattern | "when_clause"> | Leaf | string)[],
  ): Built<"switch_expression_arm">;
  /**
   * Builds a `switch_section`.
   *
   * ```text
   * (case (expression | pattern [when_clause]) | default) : [statement…]
   * ```
   *
   * Optional: `children`.
   * Keywords: `case`, `default`.
   */
  switchSection(
    input?:
      | Input.SwitchSection
      | (Child<Kind.Expression | Kind.Pattern | Kind.Statement | "when_clause"> | Leaf | string)[],
  ): Built<"switch_section">;
  /**
   * Builds a `switch_statement`.
   *
   * ```text
   * switch (( ‹value› ) | ‹value›) ‹body›
   * ```
   *
   * Required: `value`.
   * Optional: `body`.
   */
  switchStatement(input: Input.SwitchStatement): Built<"switch_statement">;
  /**
   * Builds a `throw_expression`.
   *
   * ```text
   * throw expression
   * ```
   *
   * Required: `children`.
   */
  throwExpression(
    input: Input.ThrowExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"throw_expression">;
  /**
   * Builds a `throw_statement`.
   *
   * ```text
   * throw [expression] ;
   * ```
   *
   * Optional: `children`.
   */
  throwStatement(
    input?: Input.ThrowStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"throw_statement">;
  /**
   * Builds a `try_statement`.
   *
   * ```text
   * try ‹body› [catch_clause…] [finally_clause]
   * ```
   *
   * Optional: `body`, `children`.
   */
  tryStatement(
    input?: Input.TryStatement | Child<"catch_clause" | "finally_clause">[],
  ): Built<"try_statement">;
  /**
   * Builds a `tuple_element`.
   *
   * ```text
   * ‹type› [‹name›]
   * ```
   *
   * Required: `type`.
   * Optional: `name`.
   */
  tupleElement(input: Input.TupleElement): Built<"tuple_element">;
  /**
   * Builds a `tuple_expression`.
   *
   * ```text
   * ( argument , argument… )
   * ```
   *
   * Required: `children`.
   */
  tupleExpression(input: Input.TupleExpression | Child<"argument">[]): Built<"tuple_expression">;
  /**
   * Builds a `tuple_pattern`.
   *
   * ```text
   * ( (‹name› | discard | tuple_pattern) [, (‹name› | discard | tuple_pattern)…] )
   * ```
   *
   * Optional: `name`, `children`.
   */
  tuplePattern(
    input?: Input.TuplePattern | (Child<"discard" | "tuple_pattern"> | Leaf | string)[],
  ): Built<"tuple_pattern">;
  /**
   * Builds a `tuple_type`.
   *
   * ```text
   * ( tuple_element , tuple_element… )
   * ```
   *
   * Required: `children`.
   */
  tupleType(input: Input.TupleType | Child<"tuple_element">[]): Built<"tuple_type">;
  /**
   * Builds a `type_argument_list`.
   *
   * ```text
   * < ([,…] | type [, type…]) >
   * ```
   *
   * Optional: `children`.
   */
  typeArgumentList(
    input?: Input.TypeArgumentList | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"type_argument_list">;
  /**
   * Builds a `type_parameter`.
   *
   * ```text
   * [attribute_list…] [in | out] ‹name›
   * ```
   *
   * Required: `name`.
   * Optional: `children`.
   * Keywords: `in`, `out`.
   */
  typeParameter(input: Input.TypeParameter): Built<"type_parameter">;
  /**
   * Builds a `type_parameter_constraint`.
   *
   * ```text
   * (class [?] | struct | notnull | unmanaged | constructor_constraint | ‹type›)
   * ```
   *
   * Optional: `type`, `children`.
   * Keywords: `class ?`, `notnull`, `struct`, `unmanaged`.
   */
  typeParameterConstraint(
    input?: Input.TypeParameterConstraint | (Child<"constructor_constraint"> | Leaf | string)[],
  ): Built<"type_parameter_constraint">;
  /**
   * Builds a `type_parameter_constraints_clause`.
   *
   * ```text
   * where identifier : type_parameter_constraint [, type_parameter_constraint…]
   * ```
   *
   * Required: `children`.
   */
  typeParameterConstraintsClause(
    input:
      | Input.TypeParameterConstraintsClause
      | (Child<"identifier" | "type_parameter_constraint"> | Leaf | string)[],
  ): Built<"type_parameter_constraints_clause">;
  /**
   * Builds a `type_parameter_list`.
   *
   * ```text
   * < type_parameter [, type_parameter…] >
   * ```
   *
   * Required: `children`.
   */
  typeParameterList(
    input: Input.TypeParameterList | Child<"type_parameter">[],
  ): Built<"type_parameter_list">;
  /**
   * Builds a `type_pattern`.
   *
   * ```text
   * ‹type›
   * ```
   *
   * Required: `type`.
   */
  typePattern(input: Input.TypePattern): Built<"type_pattern">;
  /**
   * Builds a `typeof_expression`.
   *
   * ```text
   * typeof ( ‹type› )
   * ```
   *
   * Required: `type`.
   */
  typeofExpression(input: Input.TypeofExpression): Built<"typeof_expression">;
  /**
   * Builds a `unary_expression`.
   *
   * ```text
   * preproc_unary_expression
   * ```
   *
   * Required: `argument`, `operator`.
   */
  unaryExpression(input: Input.UnaryExpression): Built<"unary_expression">;
  /**
   * Builds a `unsafe_statement`.
   *
   * ```text
   * unsafe block
   * ```
   *
   * Optional: `children`.
   */
  unsafeStatement(input?: Input.UnsafeStatement | Child<"block">[]): Built<"unsafe_statement">;
  /**
   * Builds a `using_directive`.
   *
   * ```text
   * [global] using ([unsafe] ‹name› = type | [static] [unsafe] (alias_qualified_name | qualified_name | (identifier | generic_name))) ;
   * ```
   *
   * Required: `children`.
   * Optional: `name`.
   * Keywords: `global`, `static`, `unsafe`.
   */
  usingDirective(
    input: Input.UsingDirective | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"using_directive">;
  /**
   * Builds a `using_statement`.
   *
   * ```text
   * [await] using ( (variable_declaration | expression) ) ‹body›
   * ```
   *
   * Required: `body`, `children`.
   * Keywords: `await`.
   */
  usingStatement(input: Input.UsingStatement): Built<"using_statement">;
  /**
   * Builds a `var_pattern`.
   *
   * ```text
   * var (discard | parenthesized_variable_designation | ‹name›)
   * ```
   *
   * Optional: `name`, `children`.
   */
  varPattern(
    input?:
      | Input.VarPattern
      | (Child<"discard" | "parenthesized_variable_designation" | "identifier"> | Leaf | string)[],
  ): Built<"var_pattern">;
  /**
   * Builds a `variable_declaration`.
   *
   * ```text
   * ‹type› variable_declarator [, variable_declarator…]
   * ```
   *
   * Required: `type`, `children`.
   */
  variableDeclaration(input: Input.VariableDeclaration): Built<"variable_declaration">;
  /**
   * Builds a `variable_declarator`.
   *
   * ```text
   * (‹name› | tuple_pattern) [bracketed_argument_list] [= expression]
   * ```
   *
   * Optional: `name`, `children`.
   */
  variableDeclarator(
    input?:
      | Input.VariableDeclarator
      | (Child<"bracketed_argument_list" | Kind.Expression | "tuple_pattern"> | Leaf | string)[],
  ): Built<"variable_declarator">;
  /**
   * Builds a `when_clause`.
   *
   * ```text
   * when expression
   * ```
   *
   * Required: `children`.
   */
  whenClause(
    input: Input.WhenClause | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"when_clause">;
  /**
   * Builds a `where_clause`.
   *
   * ```text
   * where expression
   * ```
   *
   * Required: `children`.
   */
  whereClause(
    input: Input.WhereClause | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"where_clause">;
  /**
   * Builds a `while_statement`.
   *
   * ```text
   * while ( ‹condition› ) ‹body›
   * ```
   *
   * Required: `body`, `condition`.
   */
  whileStatement(input: Input.WhileStatement): Built<"while_statement">;
  /**
   * Builds a `with_expression`.
   *
   * ```text
   * expression with { [with_initializer [, with_initializer…]] }
   * ```
   *
   * Required: `children`.
   */
  withExpression(
    input: Input.WithExpression | (Child<Kind.Expression | "with_initializer"> | Leaf | string)[],
  ): Built<"with_expression">;
  /**
   * Builds a `with_initializer`.
   *
   * ```text
   * identifier = expression
   * ```
   *
   * Required: `children`.
   */
  withInitializer(
    input: Input.WithInitializer | (Child<Kind.Expression | "identifier"> | Leaf | string)[],
  ): Built<"with_initializer">;
  /**
   * Builds a `yield_statement`.
   *
   * ```text
   * yield (return expression | break) ;
   * ```
   *
   * Optional: `children`.
   * Keywords: `break`.
   */
  yieldStatement(
    input?: Input.YieldStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"yield_statement">;
  /**
   * A `character_literal_content`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  characterLiteralContent(text?: string): Built<"character_literal_content">;
  /**
   * A `comment`, from its text.
   *
   * ```text
   * (// ‹text› | /* ‹text› /)
   * ```
   */
  comment(text?: string): Built<"comment">;
  /**
   * A `discard`, from its text.
   *
   * ```text
   * _
   * ```
   */
  discard(text?: string): Built<"discard">;
  /**
   * A `escape_sequence`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  escapeSequence(text?: string): Built<"escape_sequence">;
  /**
   * A `integer_literal`, from its text.
   *
   * ```text
   * ‹text› [‹text›]
   * ```
   */
  integerLiteral(text?: string): Built<"integer_literal">;
  /** A `interpolation_brace`, from its text. */
  interpolationBrace(text?: string): Built<"interpolation_brace">;
  /** A `interpolation_quote`, from its text. */
  interpolationQuote(text?: string): Built<"interpolation_quote">;
  /** A `interpolation_start`, from its text. */
  interpolationStart(text?: string): Built<"interpolation_start">;
  /**
   * A `null_literal`, from its text.
   *
   * ```text
   * null
   * ```
   */
  nullLiteral(text?: string): Built<"null_literal">;
  /**
   * A `predefined_type`, from its text.
   *
   * ```text
   * (bool | byte | char | decimal | double | float | int | long | object | sbyte | short | string | uint | ulong | ushort | nint | nuint | void)
   * ```
   */
  predefinedType(text?: string): Built<"predefined_type">;
  /**
   * A `preproc_arg`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  preprocArg(text?: string): Built<"preproc_arg">;
  /** A `raw_string_content`, from its text. */
  rawStringContent(text?: string): Built<"raw_string_content">;
  /** A `raw_string_end`, from its text. */
  rawStringEnd(text?: string): Built<"raw_string_end">;
  /** A `raw_string_start`, from its text. */
  rawStringStart(text?: string): Built<"raw_string_start">;
  /**
   * A `real_literal`, from its text.
   *
   * ```text
   * (‹text› . ‹text› [‹text›] [‹text›] | . ‹text› [‹text›] [‹text›] | ‹text› ‹text› [‹text›] | ‹text› ‹text›)
   * ```
   */
  realLiteral(text?: string): Built<"real_literal">;
  /**
   * A `shebang_directive`, from its text.
   *
   * ```text
   * #! ‹text›
   * ```
   */
  shebangDirective(text?: string): Built<"shebang_directive">;
  /** A `string_content`, from its text. */
  stringContent(text?: string): Built<"string_content">;
  /**
   * A `string_literal_encoding`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  stringLiteralEncoding(text?: string): Built<"string_literal_encoding">;
  /**
   * A `verbatim_string_literal`, from its text.
   *
   * ```text
   * @" [(‹text› | "")…] " [‹text›]
   * ```
   */
  verbatimStringLiteral(text?: string): Built<"verbatim_string_literal">;
}
