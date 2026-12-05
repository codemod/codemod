// Auto-generated from tree-sitter-cpp
/* eslint-disable */
/* prettier-ignore */
type cppTypes = {"_abstract_declarator":{"type":"_abstract_declarator","named":true,"subtypes":[{"type":"abstract_array_declarator","named":true},{"type":"abstract_function_declarator","named":true},{"type":"abstract_parenthesized_declarator","named":true},{"type":"abstract_pointer_declarator","named":true},{"type":"abstract_reference_declarator","named":true}]},"_declarator":{"type":"_declarator","named":true,"subtypes":[{"type":"array_declarator","named":true},{"type":"attributed_declarator","named":true},{"type":"destructor_name","named":true},{"type":"function_declarator","named":true},{"type":"identifier","named":true},{"type":"operator_name","named":true},{"type":"parenthesized_declarator","named":true},{"type":"pointer_declarator","named":true},{"type":"qualified_identifier","named":true},{"type":"reference_declarator","named":true},{"type":"structured_binding_declarator","named":true},{"type":"template_function","named":true}]},"_field_declarator":{"type":"_field_declarator","named":true,"subtypes":[{"type":"array_declarator","named":true},{"type":"attributed_declarator","named":true},{"type":"field_identifier","named":true},{"type":"function_declarator","named":true},{"type":"operator_name","named":true},{"type":"parenthesized_declarator","named":true},{"type":"pointer_declarator","named":true},{"type":"reference_declarator","named":true},{"type":"template_method","named":true}]},"_type_declarator":{"type":"_type_declarator","named":true,"subtypes":[{"type":"array_declarator","named":true},{"type":"attributed_declarator","named":true},{"type":"function_declarator","named":true},{"type":"parenthesized_declarator","named":true},{"type":"pointer_declarator","named":true},{"type":"primitive_type","named":true},{"type":"reference_declarator","named":true},{"type":"type_identifier","named":true}]},"expression":{"type":"expression","named":true,"subtypes":[{"type":"alignof_expression","named":true},{"type":"assignment_expression","named":true},{"type":"binary_expression","named":true},{"type":"call_expression","named":true},{"type":"cast_expression","named":true},{"type":"char_literal","named":true},{"type":"co_await_expression","named":true},{"type":"compound_literal_expression","named":true},{"type":"concatenated_string","named":true},{"type":"conditional_expression","named":true},{"type":"delete_expression","named":true},{"type":"extension_expression","named":true},{"type":"false","named":true},{"type":"field_expression","named":true},{"type":"fold_expression","named":true},{"type":"generic_expression","named":true},{"type":"gnu_asm_expression","named":true},{"type":"identifier","named":true},{"type":"lambda_expression","named":true},{"type":"new_expression","named":true},{"type":"null","named":true},{"type":"number_literal","named":true},{"type":"offsetof_expression","named":true},{"type":"parameter_pack_expansion","named":true},{"type":"parenthesized_expression","named":true},{"type":"pointer_expression","named":true},{"type":"qualified_identifier","named":true},{"type":"raw_string_literal","named":true},{"type":"requires_clause","named":true},{"type":"requires_expression","named":true},{"type":"sizeof_expression","named":true},{"type":"string_literal","named":true},{"type":"subscript_expression","named":true},{"type":"template_function","named":true},{"type":"this","named":true},{"type":"true","named":true},{"type":"unary_expression","named":true},{"type":"update_expression","named":true},{"type":"user_defined_literal","named":true}]},"statement":{"type":"statement","named":true,"subtypes":[{"type":"attributed_statement","named":true},{"type":"break_statement","named":true},{"type":"case_statement","named":true},{"type":"co_return_statement","named":true},{"type":"co_yield_statement","named":true},{"type":"compound_statement","named":true},{"type":"continue_statement","named":true},{"type":"do_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_range_loop","named":true},{"type":"for_statement","named":true},{"type":"goto_statement","named":true},{"type":"if_statement","named":true},{"type":"labeled_statement","named":true},{"type":"return_statement","named":true},{"type":"seh_leave_statement","named":true},{"type":"seh_try_statement","named":true},{"type":"switch_statement","named":true},{"type":"throw_statement","named":true},{"type":"try_statement","named":true},{"type":"while_statement","named":true}]},"type_specifier":{"type":"type_specifier","named":true,"subtypes":[{"type":"class_specifier","named":true},{"type":"decltype","named":true},{"type":"dependent_type","named":true},{"type":"enum_specifier","named":true},{"type":"placeholder_type_specifier","named":true},{"type":"primitive_type","named":true},{"type":"qualified_identifier","named":true},{"type":"sized_type_specifier","named":true},{"type":"struct_specifier","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true},{"type":"union_specifier","named":true}]},"abstract_array_declarator":{"type":"abstract_array_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true}]},"size":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"type_qualifier","named":true}]}},"abstract_function_declarator":{"type":"abstract_function_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"gnu_asm_expression","named":true},{"type":"noexcept","named":true},{"type":"ref_qualifier","named":true},{"type":"requires_clause","named":true},{"type":"throw_specifier","named":true},{"type":"trailing_return_type","named":true},{"type":"type_qualifier","named":true},{"type":"virtual_specifier","named":true}]}},"abstract_parenthesized_declarator":{"type":"abstract_parenthesized_declarator","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_abstract_declarator","named":true},{"type":"ms_call_modifier","named":true}]}},"abstract_pointer_declarator":{"type":"abstract_pointer_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"ms_pointer_modifier","named":true},{"type":"type_qualifier","named":true}]}},"abstract_reference_declarator":{"type":"abstract_reference_declarator","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true}]}},"access_specifier":{"type":"access_specifier","named":true,"fields":{}},"alias_declaration":{"type":"alias_declaration","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true}]}},"alignas_qualifier":{"type":"alignas_qualifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"type_descriptor","named":true}]}},"alignof_expression":{"type":"alignof_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]}}},"argument_list":{"type":"argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"compound_statement","named":true},{"type":"expression","named":true},{"type":"initializer_list","named":true},{"type":"preproc_defined","named":true}]}},"array_declarator":{"type":"array_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true}]},"size":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"type_qualifier","named":true}]}},"assignment_expression":{"type":"assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true}]}}},"attribute":{"type":"attribute","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"prefix":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]}},"attribute_declaration":{"type":"attribute_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute","named":true}]}},"attribute_specifier":{"type":"attribute_specifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]}},"attributed_declarator":{"type":"attributed_declarator","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true},{"type":"attribute_declaration","named":true}]}},"attributed_statement":{"type":"attributed_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute_declaration","named":true},{"type":"statement","named":true}]}},"base_class_clause":{"type":"base_class_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"access_specifier","named":true},{"type":"attribute_declaration","named":true},{"type":"qualified_identifier","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}},"binary_expression":{"type":"binary_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"preproc_defined","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"preproc_defined","named":true}]}}},"bitfield_clause":{"type":"bitfield_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"break_statement":{"type":"break_statement","named":true,"fields":{}},"call_expression":{"type":"call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"primitive_type","named":true}]}}},"case_statement":{"type":"case_statement","named":true,"fields":{"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attributed_statement","named":true},{"type":"break_statement","named":true},{"type":"co_return_statement","named":true},{"type":"co_yield_statement","named":true},{"type":"compound_statement","named":true},{"type":"continue_statement","named":true},{"type":"declaration","named":true},{"type":"do_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_range_loop","named":true},{"type":"for_statement","named":true},{"type":"goto_statement","named":true},{"type":"if_statement","named":true},{"type":"labeled_statement","named":true},{"type":"return_statement","named":true},{"type":"seh_leave_statement","named":true},{"type":"seh_try_statement","named":true},{"type":"switch_statement","named":true},{"type":"throw_statement","named":true},{"type":"try_statement","named":true},{"type":"type_definition","named":true},{"type":"while_statement","named":true}]}},"cast_expression":{"type":"cast_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"catch_clause":{"type":"catch_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]}}},"char_literal":{"type":"char_literal","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"character","named":true},{"type":"escape_sequence","named":true}]}},"class_specifier":{"type":"class_specifier","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"field_declaration_list","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"qualified_identifier","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"alignas_qualifier","named":true},{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"base_class_clause","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"virtual_specifier","named":true}]}},"co_await_expression":{"type":"co_await_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"co_return_statement":{"type":"co_return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"co_yield_statement":{"type":"co_yield_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"comma_expression":{"type":"comma_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}}},"compound_literal_expression":{"type":"compound_literal_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"primitive_type","named":true},{"type":"qualified_identifier","named":true},{"type":"template_type","named":true},{"type":"type_descriptor","named":true},{"type":"type_identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"initializer_list","named":true}]}}},"compound_requirement":{"type":"compound_requirement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"trailing_return_type","named":true}]}},"compound_statement":{"type":"compound_statement","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"alias_declaration","named":true},{"type":"concept_definition","named":true},{"type":"declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"namespace_alias_definition","named":true},{"type":"namespace_definition","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"static_assert_declaration","named":true},{"type":"template_declaration","named":true},{"type":"template_instantiation","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true},{"type":"using_declaration","named":true}]}},"concatenated_string":{"type":"concatenated_string","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"raw_string_literal","named":true},{"type":"string_literal","named":true}]}},"concept_definition":{"type":"concept_definition","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"condition_clause":{"type":"condition_clause","named":true,"fields":{"initializer":{"multiple":false,"required":false,"types":[{"type":"init_statement","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"comma_expression","named":true},{"type":"declaration","named":true},{"type":"expression","named":true}]}}},"conditional_expression":{"type":"conditional_expression","named":true,"fields":{"alternative":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"consequence":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}}},"constraint_conjunction":{"type":"constraint_conjunction","named":true,"fields":{"left":{"multiple":true,"required":true,"types":[{"type":"constraint_conjunction","named":true},{"type":"constraint_disjunction","named":true},{"type":"expression","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":true,"required":true,"types":[{"type":"constraint_conjunction","named":true},{"type":"constraint_disjunction","named":true},{"type":"expression","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}}},"constraint_disjunction":{"type":"constraint_disjunction","named":true,"fields":{"left":{"multiple":true,"required":true,"types":[{"type":"constraint_conjunction","named":true},{"type":"constraint_disjunction","named":true},{"type":"expression","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":true,"required":true,"types":[{"type":"constraint_conjunction","named":true},{"type":"constraint_disjunction","named":true},{"type":"expression","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}}},"continue_statement":{"type":"continue_statement","named":true,"fields":{}},"declaration":{"type":"declaration","named":true,"fields":{"declarator":{"multiple":true,"required":true,"types":[{"type":"_declarator","named":true},{"type":"gnu_asm_expression","named":true},{"type":"init_declarator","named":true},{"type":"operator_cast","named":true}]},"default_value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_specifier","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"explicit_function_specifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"declaration_list":{"type":"declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"alias_declaration","named":true},{"type":"concept_definition","named":true},{"type":"declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"namespace_alias_definition","named":true},{"type":"namespace_definition","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"static_assert_declaration","named":true},{"type":"template_declaration","named":true},{"type":"template_instantiation","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true},{"type":"using_declaration","named":true}]}},"decltype":{"type":"decltype","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"auto","named":true},{"type":"expression","named":true}]}},"default_method_clause":{"type":"default_method_clause","named":true,"fields":{}},"delete_expression":{"type":"delete_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"delete_method_clause":{"type":"delete_method_clause","named":true,"fields":{}},"dependent_name":{"type":"dependent_name","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"template_function","named":true},{"type":"template_method","named":true},{"type":"template_type","named":true}]}},"dependent_type":{"type":"dependent_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"destructor_name":{"type":"destructor_name","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"do_statement":{"type":"do_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"else_clause":{"type":"else_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}},"enum_specifier":{"type":"enum_specifier","named":true,"fields":{"base":{"multiple":false,"required":false,"types":[{"type":"primitive_type","named":true},{"type":"qualified_identifier","named":true},{"type":"sized_type_specifier","named":true},{"type":"type_identifier","named":true}]},"body":{"multiple":false,"required":false,"types":[{"type":"enumerator_list","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"qualified_identifier","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"attribute_specifier","named":true}]}},"enumerator":{"type":"enumerator","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"enumerator_list":{"type":"enumerator_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"enumerator","named":true},{"type":"preproc_call","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true}]}},"explicit_function_specifier":{"type":"explicit_function_specifier","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}},"extension_expression":{"type":"extension_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"field_declaration":{"type":"field_declaration","named":true,"fields":{"declarator":{"multiple":true,"required":false,"types":[{"type":"_field_declarator","named":true}]},"default_value":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"bitfield_clause","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"field_declaration_list":{"type":"field_declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"access_specifier","named":true},{"type":"alias_declaration","named":true},{"type":"declaration","named":true},{"type":"field_declaration","named":true},{"type":"friend_declaration","named":true},{"type":"function_definition","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"static_assert_declaration","named":true},{"type":"template_declaration","named":true},{"type":"type_definition","named":true},{"type":"using_declaration","named":true}]}},"field_designator":{"type":"field_designator","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true}]}},"field_expression":{"type":"field_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"field":{"multiple":false,"required":true,"types":[{"type":"dependent_name","named":true},{"type":"destructor_name","named":true},{"type":"field_identifier","named":true},{"type":"qualified_identifier","named":true},{"type":"template_method","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"field_initializer":{"type":"field_initializer","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"argument_list","named":true},{"type":"field_identifier","named":true},{"type":"initializer_list","named":true},{"type":"qualified_identifier","named":true},{"type":"template_method","named":true}]}},"field_initializer_list":{"type":"field_initializer_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"field_initializer","named":true}]}},"fold_expression":{"type":"fold_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"for_range_loop":{"type":"for_range_loop","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true}]},"initializer":{"multiple":false,"required":false,"types":[{"type":"init_statement","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"for_statement":{"type":"for_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]},"initializer":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"declaration","named":true},{"type":"expression","named":true}]},"update":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}}},"friend_declaration":{"type":"friend_declaration","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"declaration","named":true},{"type":"function_definition","named":true},{"type":"qualified_identifier","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}},"function_declarator":{"type":"function_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"gnu_asm_expression","named":true},{"type":"noexcept","named":true},{"type":"ref_qualifier","named":true},{"type":"requires_clause","named":true},{"type":"throw_specifier","named":true},{"type":"trailing_return_type","named":true},{"type":"type_qualifier","named":true},{"type":"virtual_specifier","named":true}]}},"function_definition":{"type":"function_definition","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"compound_statement","named":true},{"type":"try_statement","named":true}]},"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"operator_cast","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"default_method_clause","named":true},{"type":"delete_method_clause","named":true},{"type":"explicit_function_specifier","named":true},{"type":"field_initializer_list","named":true},{"type":"ms_call_modifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"pure_virtual_clause","named":true},{"type":"storage_class_specifier","named":true},{"type":"try_statement","named":true},{"type":"type_qualifier","named":true}]}},"generic_expression":{"type":"generic_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"type_descriptor","named":true}]}},"gnu_asm_clobber_list":{"type":"gnu_asm_clobber_list","named":true,"fields":{"register":{"multiple":true,"required":false,"types":[{"type":"concatenated_string","named":true},{"type":"raw_string_literal","named":true},{"type":"string_literal","named":true}]}}},"gnu_asm_expression":{"type":"gnu_asm_expression","named":true,"fields":{"assembly_code":{"multiple":false,"required":true,"types":[{"type":"concatenated_string","named":true},{"type":"raw_string_literal","named":true},{"type":"string_literal","named":true}]},"clobbers":{"multiple":false,"required":false,"types":[{"type":"gnu_asm_clobber_list","named":true}]},"goto_labels":{"multiple":false,"required":false,"types":[{"type":"gnu_asm_goto_list","named":true}]},"input_operands":{"multiple":false,"required":false,"types":[{"type":"gnu_asm_input_operand_list","named":true}]},"output_operands":{"multiple":false,"required":false,"types":[{"type":"gnu_asm_output_operand_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"gnu_asm_qualifier","named":true}]}},"gnu_asm_goto_list":{"type":"gnu_asm_goto_list","named":true,"fields":{"label":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]}}},"gnu_asm_input_operand":{"type":"gnu_asm_input_operand","named":true,"fields":{"constraint":{"multiple":false,"required":true,"types":[{"type":"string_literal","named":true}]},"symbol":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"gnu_asm_input_operand_list":{"type":"gnu_asm_input_operand_list","named":true,"fields":{"operand":{"multiple":true,"required":false,"types":[{"type":"gnu_asm_input_operand","named":true}]}}},"gnu_asm_output_operand":{"type":"gnu_asm_output_operand","named":true,"fields":{"constraint":{"multiple":false,"required":true,"types":[{"type":"string_literal","named":true}]},"symbol":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}}},"gnu_asm_output_operand_list":{"type":"gnu_asm_output_operand_list","named":true,"fields":{"operand":{"multiple":true,"required":false,"types":[{"type":"gnu_asm_output_operand","named":true}]}}},"gnu_asm_qualifier":{"type":"gnu_asm_qualifier","named":true,"fields":{}},"goto_statement":{"type":"goto_statement","named":true,"fields":{"label":{"multiple":false,"required":true,"types":[{"type":"statement_identifier","named":true}]}}},"if_statement":{"type":"if_statement","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else_clause","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"condition_clause","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}}},"init_declarator":{"type":"init_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true},{"type":"expression","named":true},{"type":"initializer_list","named":true}]}}},"init_statement":{"type":"init_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"alias_declaration","named":true},{"type":"declaration","named":true},{"type":"expression_statement","named":true},{"type":"type_definition","named":true}]}},"initializer_list":{"type":"initializer_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true},{"type":"initializer_pair","named":true}]}},"initializer_pair":{"type":"initializer_pair","named":true,"fields":{"designator":{"multiple":true,"required":true,"types":[{"type":"field_designator","named":true},{"type":"field_identifier","named":true},{"type":"subscript_designator","named":true},{"type":"subscript_range_designator","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true}]}}},"labeled_statement":{"type":"labeled_statement","named":true,"fields":{"label":{"multiple":false,"required":true,"types":[{"type":"statement_identifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"declaration","named":true},{"type":"statement","named":true}]}},"lambda_capture_specifier":{"type":"lambda_capture_specifier","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"lambda_default_capture","named":true}]}},"lambda_default_capture":{"type":"lambda_default_capture","named":true,"fields":{}},"lambda_expression":{"type":"lambda_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"captures":{"multiple":false,"required":true,"types":[{"type":"lambda_capture_specifier","named":true}]},"constraint":{"multiple":false,"required":false,"types":[{"type":"requires_clause","named":true}]},"declarator":{"multiple":false,"required":false,"types":[{"type":"abstract_function_declarator","named":true}]},"template_parameters":{"multiple":false,"required":false,"types":[{"type":"template_parameter_list","named":true}]}}},"linkage_specification":{"type":"linkage_specification","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"declaration","named":true},{"type":"declaration_list","named":true},{"type":"function_definition","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"string_literal","named":true}]}}},"ms_based_modifier":{"type":"ms_based_modifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]}},"ms_call_modifier":{"type":"ms_call_modifier","named":true,"fields":{}},"ms_declspec_modifier":{"type":"ms_declspec_modifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"ms_pointer_modifier":{"type":"ms_pointer_modifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"ms_restrict_modifier","named":true},{"type":"ms_signed_ptr_modifier","named":true},{"type":"ms_unaligned_ptr_modifier","named":true},{"type":"ms_unsigned_ptr_modifier","named":true}]}},"ms_unaligned_ptr_modifier":{"type":"ms_unaligned_ptr_modifier","named":true,"fields":{}},"namespace_alias_definition":{"type":"namespace_alias_definition","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"namespace_identifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"namespace_identifier","named":true},{"type":"nested_namespace_specifier","named":true}]}},"namespace_definition":{"type":"namespace_definition","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"namespace_identifier","named":true},{"type":"nested_namespace_specifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"attribute_declaration","named":true}]}},"nested_namespace_specifier":{"type":"nested_namespace_specifier","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"namespace_identifier","named":true},{"type":"nested_namespace_specifier","named":true}]}},"new_declarator":{"type":"new_declarator","named":true,"fields":{"length":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"new_declarator","named":true}]}},"new_expression":{"type":"new_expression","named":true,"fields":{"arguments":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true},{"type":"initializer_list","named":true}]},"declarator":{"multiple":false,"required":false,"types":[{"type":"new_declarator","named":true}]},"placement":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}}},"noexcept":{"type":"noexcept","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"null":{"type":"null","named":true,"fields":{}},"offsetof_expression":{"type":"offsetof_expression","named":true,"fields":{"member":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]}}},"operator_cast":{"type":"operator_cast","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_abstract_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"operator_name":{"type":"operator_name","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"optional_parameter_declaration":{"type":"optional_parameter_declaration","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_declarator","named":true},{"type":"abstract_reference_declarator","named":true}]},"default_value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"optional_type_parameter_declaration":{"type":"optional_type_parameter_declaration","named":true,"fields":{"default_type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"type_identifier","named":true}]}}},"parameter_declaration":{"type":"parameter_declaration","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true},{"type":"_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"parameter_list":{"type":"parameter_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true},{"type":"optional_parameter_declaration","named":true},{"type":"parameter_declaration","named":true},{"type":"variadic_parameter","named":true},{"type":"variadic_parameter_declaration","named":true}]}},"parameter_pack_expansion":{"type":"parameter_pack_expansion","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"type_descriptor","named":true}]}}},"parenthesized_declarator":{"type":"parenthesized_declarator","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true},{"type":"ms_call_modifier","named":true}]}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"comma_expression","named":true},{"type":"compound_statement","named":true},{"type":"expression","named":true},{"type":"preproc_defined","named":true}]}},"placeholder_type_specifier":{"type":"placeholder_type_specifier","named":true,"fields":{"constraint":{"multiple":false,"required":false,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"auto","named":true},{"type":"decltype","named":true}]}},"pointer_declarator":{"type":"pointer_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"ms_based_modifier","named":true},{"type":"ms_pointer_modifier","named":true},{"type":"type_qualifier","named":true}]}},"pointer_expression":{"type":"pointer_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"pointer_type_declarator":{"type":"pointer_type_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_type_declarator","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"ms_based_modifier","named":true},{"type":"ms_pointer_modifier","named":true},{"type":"type_qualifier","named":true}]}},"preproc_call":{"type":"preproc_call","named":true,"fields":{"argument":{"multiple":false,"required":false,"types":[{"type":"preproc_arg","named":true}]},"directive":{"multiple":false,"required":true,"types":[{"type":"preproc_directive","named":true}]}}},"preproc_def":{"type":"preproc_def","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"preproc_arg","named":true}]}}},"preproc_defined":{"type":"preproc_defined","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"preproc_elif":{"type":"preproc_elif","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_elifdef","named":true},{"type":"preproc_else","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"call_expression","named":true},{"type":"char_literal","named":true},{"type":"identifier","named":true},{"type":"number_literal","named":true},{"type":"parenthesized_expression","named":true},{"type":"preproc_defined","named":true},{"type":"unary_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"access_specifier","named":true},{"type":"alias_declaration","named":true},{"type":"concept_definition","named":true},{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"friend_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"namespace_alias_definition","named":true},{"type":"namespace_definition","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"static_assert_declaration","named":true},{"type":"template_declaration","named":true},{"type":"template_instantiation","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true},{"type":"using_declaration","named":true}]}},"preproc_elifdef":{"type":"preproc_elifdef","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_elifdef","named":true},{"type":"preproc_else","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"access_specifier","named":true},{"type":"alias_declaration","named":true},{"type":"concept_definition","named":true},{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"friend_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"namespace_alias_definition","named":true},{"type":"namespace_definition","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"static_assert_declaration","named":true},{"type":"template_declaration","named":true},{"type":"template_instantiation","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true},{"type":"using_declaration","named":true}]}},"preproc_else":{"type":"preproc_else","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"access_specifier","named":true},{"type":"alias_declaration","named":true},{"type":"concept_definition","named":true},{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"friend_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"namespace_alias_definition","named":true},{"type":"namespace_definition","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"static_assert_declaration","named":true},{"type":"template_declaration","named":true},{"type":"template_instantiation","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true},{"type":"using_declaration","named":true}]}},"preproc_function_def":{"type":"preproc_function_def","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"preproc_params","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"preproc_arg","named":true}]}}},"preproc_if":{"type":"preproc_if","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_elifdef","named":true},{"type":"preproc_else","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"call_expression","named":true},{"type":"char_literal","named":true},{"type":"identifier","named":true},{"type":"number_literal","named":true},{"type":"parenthesized_expression","named":true},{"type":"preproc_defined","named":true},{"type":"unary_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"access_specifier","named":true},{"type":"alias_declaration","named":true},{"type":"concept_definition","named":true},{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"friend_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"namespace_alias_definition","named":true},{"type":"namespace_definition","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"static_assert_declaration","named":true},{"type":"template_declaration","named":true},{"type":"template_instantiation","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true},{"type":"using_declaration","named":true}]}},"preproc_ifdef":{"type":"preproc_ifdef","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_elifdef","named":true},{"type":"preproc_else","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"access_specifier","named":true},{"type":"alias_declaration","named":true},{"type":"concept_definition","named":true},{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"friend_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"namespace_alias_definition","named":true},{"type":"namespace_definition","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"static_assert_declaration","named":true},{"type":"template_declaration","named":true},{"type":"template_instantiation","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true},{"type":"using_declaration","named":true}]}},"preproc_include":{"type":"preproc_include","named":true,"fields":{"path":{"multiple":false,"required":true,"types":[{"type":"call_expression","named":true},{"type":"identifier","named":true},{"type":"string_literal","named":true},{"type":"system_lib_string","named":true}]}}},"preproc_params":{"type":"preproc_params","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]}},"pure_virtual_clause":{"type":"pure_virtual_clause","named":true,"fields":{}},"qualified_identifier":{"type":"qualified_identifier","named":true,"fields":{"name":{"multiple":true,"required":true,"types":[{"type":"dependent_name","named":true},{"type":"destructor_name","named":true},{"type":"field_identifier","named":true},{"type":"identifier","named":true},{"type":"operator_cast","named":true},{"type":"operator_name","named":true},{"type":"pointer_type_declarator","named":true},{"type":"qualified_identifier","named":true},{"type":"template_function","named":true},{"type":"template_method","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]},"scope":{"multiple":false,"required":false,"types":[{"type":"decltype","named":true},{"type":"dependent_name","named":true},{"type":"namespace_identifier","named":true},{"type":"template_type","named":true}]}}},"raw_string_literal":{"type":"raw_string_literal","named":true,"fields":{"delimiter":{"multiple":false,"required":false,"types":[{"type":"raw_string_delimiter","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"raw_string_content","named":true},{"type":"raw_string_delimiter","named":true}]}},"ref_qualifier":{"type":"ref_qualifier","named":true,"fields":{}},"reference_declarator":{"type":"reference_declarator","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true},{"type":"variadic_declarator","named":true}]}},"requirement_seq":{"type":"requirement_seq","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"compound_requirement","named":true},{"type":"simple_requirement","named":true},{"type":"type_requirement","named":true}]}},"requires_clause":{"type":"requires_clause","named":true,"fields":{"constraint":{"multiple":true,"required":true,"types":[{"type":"constraint_conjunction","named":true},{"type":"constraint_disjunction","named":true},{"type":"expression","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}}},"requires_expression":{"type":"requires_expression","named":true,"fields":{"parameters":{"multiple":false,"required":false,"types":[{"type":"parameter_list","named":true}]},"requirements":{"multiple":false,"required":true,"types":[{"type":"requirement_seq","named":true}]}}},"return_statement":{"type":"return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true},{"type":"initializer_list","named":true}]}},"seh_except_clause":{"type":"seh_except_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"filter":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"seh_finally_clause":{"type":"seh_finally_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]}}},"seh_leave_statement":{"type":"seh_leave_statement","named":true,"fields":{}},"seh_try_statement":{"type":"seh_try_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"seh_except_clause","named":true},{"type":"seh_finally_clause","named":true}]}},"simple_requirement":{"type":"simple_requirement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}},"sized_type_specifier":{"type":"sized_type_specifier","named":true,"fields":{"type":{"multiple":false,"required":false,"types":[{"type":"primitive_type","named":true},{"type":"type_identifier","named":true}]}}},"sizeof_expression":{"type":"sizeof_expression","named":true,"fields":{"type":{"multiple":false,"required":false,"types":[{"type":"type_descriptor","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"static_assert_declaration":{"type":"static_assert_declaration","named":true,"fields":{"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"message":{"multiple":false,"required":false,"types":[{"type":"concatenated_string","named":true},{"type":"raw_string_literal","named":true},{"type":"string_literal","named":true}]}}},"storage_class_specifier":{"type":"storage_class_specifier","named":true,"fields":{}},"string_literal":{"type":"string_literal","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"string_content","named":true}]}},"struct_specifier":{"type":"struct_specifier","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"field_declaration_list","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"qualified_identifier","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"alignas_qualifier","named":true},{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"base_class_clause","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"virtual_specifier","named":true}]}},"structured_binding_declarator":{"type":"structured_binding_declarator","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]}},"subscript_argument_list":{"type":"subscript_argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true}]}},"subscript_designator":{"type":"subscript_designator","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"subscript_expression":{"type":"subscript_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"indices":{"multiple":false,"required":true,"types":[{"type":"subscript_argument_list","named":true}]}}},"subscript_range_designator":{"type":"subscript_range_designator","named":true,"fields":{"end":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"start":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"switch_statement":{"type":"switch_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"condition_clause","named":true}]}}},"template_argument_list":{"type":"template_argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"type_descriptor","named":true}]}},"template_declaration":{"type":"template_declaration","named":true,"fields":{"parameters":{"multiple":false,"required":true,"types":[{"type":"template_parameter_list","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"alias_declaration","named":true},{"type":"concept_definition","named":true},{"type":"declaration","named":true},{"type":"friend_declaration","named":true},{"type":"function_definition","named":true},{"type":"requires_clause","named":true},{"type":"template_declaration","named":true},{"type":"type_specifier","named":true}]}},"template_function":{"type":"template_function","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"template_argument_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}}},"template_instantiation":{"type":"template_instantiation","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"template_method":{"type":"template_method","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"template_argument_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true},{"type":"operator_name","named":true}]}}},"template_parameter_list":{"type":"template_parameter_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"optional_parameter_declaration","named":true},{"type":"optional_type_parameter_declaration","named":true},{"type":"parameter_declaration","named":true},{"type":"template_template_parameter_declaration","named":true},{"type":"type_parameter_declaration","named":true},{"type":"variadic_parameter_declaration","named":true},{"type":"variadic_type_parameter_declaration","named":true}]}},"template_template_parameter_declaration":{"type":"template_template_parameter_declaration","named":true,"fields":{"parameters":{"multiple":false,"required":true,"types":[{"type":"template_parameter_list","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"optional_type_parameter_declaration","named":true},{"type":"type_parameter_declaration","named":true},{"type":"variadic_type_parameter_declaration","named":true}]}},"template_type":{"type":"template_type","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"template_argument_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]}}},"throw_specifier":{"type":"throw_specifier","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"type_descriptor","named":true}]}},"throw_statement":{"type":"throw_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"trailing_return_type":{"type":"trailing_return_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]}},"translation_unit":{"type":"translation_unit","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"alias_declaration","named":true},{"type":"attributed_statement","named":true},{"type":"break_statement","named":true},{"type":"case_statement","named":true},{"type":"co_return_statement","named":true},{"type":"co_yield_statement","named":true},{"type":"compound_statement","named":true},{"type":"concept_definition","named":true},{"type":"continue_statement","named":true},{"type":"declaration","named":true},{"type":"do_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_range_loop","named":true},{"type":"for_statement","named":true},{"type":"function_definition","named":true},{"type":"goto_statement","named":true},{"type":"if_statement","named":true},{"type":"labeled_statement","named":true},{"type":"linkage_specification","named":true},{"type":"namespace_alias_definition","named":true},{"type":"namespace_definition","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"return_statement","named":true},{"type":"static_assert_declaration","named":true},{"type":"switch_statement","named":true},{"type":"template_declaration","named":true},{"type":"template_instantiation","named":true},{"type":"throw_statement","named":true},{"type":"try_statement","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true},{"type":"using_declaration","named":true},{"type":"while_statement","named":true}]}},"try_statement":{"type":"try_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"catch_clause","named":true},{"type":"field_initializer_list","named":true}]}},"type_definition":{"type":"type_definition","named":true,"fields":{"declarator":{"multiple":true,"required":true,"types":[{"type":"_type_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_specifier","named":true},{"type":"type_qualifier","named":true}]}},"type_descriptor":{"type":"type_descriptor","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"type_qualifier","named":true}]}},"type_parameter_declaration":{"type":"type_parameter_declaration","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"type_identifier","named":true}]}},"type_qualifier":{"type":"type_qualifier","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"alignas_qualifier","named":true}]}},"type_requirement":{"type":"type_requirement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"qualified_identifier","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}},"unary_expression":{"type":"unary_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"preproc_defined","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"union_specifier":{"type":"union_specifier","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"field_declaration_list","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"qualified_identifier","named":true},{"type":"template_type","named":true},{"type":"type_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"alignas_qualifier","named":true},{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"base_class_clause","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"virtual_specifier","named":true}]}},"update_expression":{"type":"update_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"user_defined_literal":{"type":"user_defined_literal","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"char_literal","named":true},{"type":"concatenated_string","named":true},{"type":"literal_suffix","named":true},{"type":"number_literal","named":true},{"type":"raw_string_literal","named":true},{"type":"string_literal","named":true}]}},"using_declaration":{"type":"using_declaration","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"qualified_identifier","named":true}]}},"variadic_declarator":{"type":"variadic_declarator","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"variadic_parameter":{"type":"variadic_parameter","named":true,"fields":{}},"variadic_parameter_declaration":{"type":"variadic_parameter_declaration","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"reference_declarator","named":true},{"type":"variadic_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"variadic_type_parameter_declaration":{"type":"variadic_type_parameter_declaration","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"type_identifier","named":true}]}},"virtual_specifier":{"type":"virtual_specifier","named":true,"fields":{}},"while_statement":{"type":"while_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"condition_clause","named":true}]}}},"auto":{"type":"auto","named":true},"character":{"type":"character","named":true},"comment":{"type":"comment","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"false":{"type":"false","named":true},"field_identifier":{"type":"field_identifier","named":true},"identifier":{"type":"identifier","named":true},"literal_suffix":{"type":"literal_suffix","named":true},"ms_restrict_modifier":{"type":"ms_restrict_modifier","named":true},"ms_signed_ptr_modifier":{"type":"ms_signed_ptr_modifier","named":true},"ms_unsigned_ptr_modifier":{"type":"ms_unsigned_ptr_modifier","named":true},"namespace_identifier":{"type":"namespace_identifier","named":true},"number_literal":{"type":"number_literal","named":true},"preproc_arg":{"type":"preproc_arg","named":true},"preproc_directive":{"type":"preproc_directive","named":true},"primitive_type":{"type":"primitive_type","named":true},"raw_string_content":{"type":"raw_string_content","named":true},"raw_string_delimiter":{"type":"raw_string_delimiter","named":true},"statement_identifier":{"type":"statement_identifier","named":true},"string_content":{"type":"string_content","named":true},"system_lib_string":{"type":"system_lib_string","named":true},"this":{"type":"this","named":true},"true":{"type":"true","named":true},"type_identifier":{"type":"type_identifier","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = cppTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "access_specifier"
  | "break_statement"
  | "continue_statement"
  | "default_method_clause"
  | "delete_method_clause"
  | "gnu_asm_qualifier"
  | "lambda_default_capture"
  | "ms_call_modifier"
  | "ms_unaligned_ptr_modifier"
  | "null"
  | "pure_virtual_clause"
  | "ref_qualifier"
  | "seh_leave_statement"
  | "storage_class_specifier"
  | "virtual_specifier"
  | "auto"
  | "character"
  | "comment"
  | "escape_sequence"
  | "false"
  | "field_identifier"
  | "identifier"
  | "literal_suffix"
  | "ms_restrict_modifier"
  | "ms_signed_ptr_modifier"
  | "ms_unsigned_ptr_modifier"
  | "namespace_identifier"
  | "number_literal"
  | "preproc_arg"
  | "preproc_directive"
  | "primitive_type"
  | "raw_string_content"
  | "raw_string_delimiter"
  | "statement_identifier"
  | "string_content"
  | "system_lib_string"
  | "this"
  | "true"
  | "type_identifier"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `_abstract_declarator`: `abstract_array_declarator`, `abstract_function_declarator`, `abstract_parenthesized_declarator`, `abstract_pointer_declarator`, `abstract_reference_declarator` */
  export type AbstractDeclarator =
    | "abstract_array_declarator"
    | "abstract_function_declarator"
    | "abstract_parenthesized_declarator"
    | "abstract_pointer_declarator"
    | "abstract_reference_declarator";
  /** `_declarator`: `array_declarator`, `attributed_declarator`, `destructor_name`, `function_declarator`, `identifier`, `operator_name`, … */
  export type Declarator =
    | "array_declarator"
    | "attributed_declarator"
    | "destructor_name"
    | "function_declarator"
    | "identifier"
    | "operator_name"
    | "parenthesized_declarator"
    | "pointer_declarator"
    | "qualified_identifier"
    | "reference_declarator"
    | "structured_binding_declarator"
    | "template_function";
  /** `_field_declarator`: `array_declarator`, `attributed_declarator`, `field_identifier`, `function_declarator`, `operator_name`, `parenthesized_declarator`, … */
  export type FieldDeclarator =
    | "array_declarator"
    | "attributed_declarator"
    | "field_identifier"
    | "function_declarator"
    | "operator_name"
    | "parenthesized_declarator"
    | "pointer_declarator"
    | "reference_declarator"
    | "template_method";
  /** `_type_declarator`: `array_declarator`, `attributed_declarator`, `function_declarator`, `parenthesized_declarator`, `pointer_declarator`, `primitive_type`, … */
  export type TypeDeclarator =
    | "array_declarator"
    | "attributed_declarator"
    | "function_declarator"
    | "parenthesized_declarator"
    | "pointer_declarator"
    | "primitive_type"
    | "reference_declarator"
    | "type_identifier";
  /** `expression`: `alignof_expression`, `assignment_expression`, `binary_expression`, `call_expression`, `cast_expression`, `char_literal`, … */
  export type Expression =
    | "alignof_expression"
    | "assignment_expression"
    | "binary_expression"
    | "call_expression"
    | "cast_expression"
    | "char_literal"
    | "co_await_expression"
    | "compound_literal_expression"
    | "concatenated_string"
    | "conditional_expression"
    | "delete_expression"
    | "extension_expression"
    | "false"
    | "field_expression"
    | "fold_expression"
    | "generic_expression"
    | "gnu_asm_expression"
    | "identifier"
    | "lambda_expression"
    | "new_expression"
    | "null"
    | "number_literal"
    | "offsetof_expression"
    | "parameter_pack_expansion"
    | "parenthesized_expression"
    | "pointer_expression"
    | "qualified_identifier"
    | "raw_string_literal"
    | "requires_clause"
    | "requires_expression"
    | "sizeof_expression"
    | "string_literal"
    | "subscript_expression"
    | "template_function"
    | "this"
    | "true"
    | "unary_expression"
    | "update_expression"
    | "user_defined_literal";
  /** `statement`: `attributed_statement`, `break_statement`, `case_statement`, `co_return_statement`, `co_yield_statement`, `compound_statement`, … */
  export type Statement =
    | "attributed_statement"
    | "break_statement"
    | "case_statement"
    | "co_return_statement"
    | "co_yield_statement"
    | "compound_statement"
    | "continue_statement"
    | "do_statement"
    | "expression_statement"
    | "for_range_loop"
    | "for_statement"
    | "goto_statement"
    | "if_statement"
    | "labeled_statement"
    | "return_statement"
    | "seh_leave_statement"
    | "seh_try_statement"
    | "switch_statement"
    | "throw_statement"
    | "try_statement"
    | "while_statement";
  /** `type_specifier`: `class_specifier`, `decltype`, `dependent_type`, `enum_specifier`, `placeholder_type_specifier`, `primitive_type`, … */
  export type TypeSpecifier =
    | "class_specifier"
    | "decltype"
    | "dependent_type"
    | "enum_specifier"
    | "placeholder_type_specifier"
    | "primitive_type"
    | "qualified_identifier"
    | "sized_type_specifier"
    | "struct_specifier"
    | "template_type"
    | "type_identifier"
    | "union_specifier";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.abstractArrayDeclarator()`: a `abstract_array_declarator`.
   *
   * ```text
   * [‹declarator›] [ [(type_qualifier | static)…] [‹size›] ]
   * ```
   */
  export interface AbstractArrayDeclarator {
    /** `_abstract_declarator` */
    declarator?: Child<Kind.AbstractDeclarator>;
    /** `expression`, or `*` */
    size?: Child<Kind.Expression> | Leaf | string | "*";
    /** The children, in order. Each is `type_qualifier` */
    children?: Child<"type_qualifier">[];
    /** Prints the `static` keyword. */
    static?: boolean;
  }
  /**
   * The input of `b.abstractFunctionDeclarator()`: a `abstract_function_declarator`.
   *
   * ```text
   * [‹declarator›] ‹parameters› [attribute_specifier… [type_qualifier…] | [attribute_specifier…] type_qualifier…] [ref_qualifier] [noexcept | t…
   * ```
   */
  export interface AbstractFunctionDeclarator {
    /** `_abstract_declarator` */
    declarator?: Child<Kind.AbstractDeclarator>;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `gnu_asm_expression`, `noexcept`, `ref_qualifier`, `requires_clause`, … */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "gnu_asm_expression"
          | "noexcept"
          | "ref_qualifier"
          | "requires_clause"
          | "throw_specifier"
          | "trailing_return_type"
          | "type_qualifier"
          | "virtual_specifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.abstractParenthesizedDeclarator()`: a `abstract_parenthesized_declarator`.
   *
   * ```text
   * ( [ms_call_modifier] )
   * ```
   */
  export interface AbstractParenthesizedDeclarator {
    /** The children, in order. Each is one of `_abstract_declarator`, `ms_call_modifier` */
    children: (Child<Kind.AbstractDeclarator | "ms_call_modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.abstractPointerDeclarator()`: a `abstract_pointer_declarator`.
   *
   * ```text
   * * [ms_pointer_modifier…] [type_qualifier…] [‹declarator›]
   * ```
   */
  export interface AbstractPointerDeclarator {
    /** `_abstract_declarator` */
    declarator?: Child<Kind.AbstractDeclarator>;
    /** The children, in order. Each is one of `ms_pointer_modifier`, `type_qualifier` */
    children?: Child<"ms_pointer_modifier" | "type_qualifier">[];
  }
  /**
   * The input of `b.abstractReferenceDeclarator()`: a `abstract_reference_declarator`.
   *
   * ```text
   * (& | &&)
   * ```
   */
  export interface AbstractReferenceDeclarator {
    /** The children, in order. Each is `_abstract_declarator` */
    children?: Child<Kind.AbstractDeclarator>[];
  }
  /**
   * The input of `b.aliasDeclaration()`: a `alias_declaration`.
   *
   * ```text
   * using ‹name› [attribute_declaration…] = ‹type› ;
   * ```
   */
  export interface AliasDeclaration {
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_descriptor` */
    type: Child<"type_descriptor">;
    /** The children, in order. Each is `attribute_declaration` */
    children?: Child<"attribute_declaration">[];
  }
  /**
   * The input of `b.alignasQualifier()`: a `alignas_qualifier`.
   *
   * ```text
   * (alignas | _Alignas) ( (expression | type_descriptor) )
   * ```
   */
  export interface AlignasQualifier {
    /** The children, in order. Each is one of `expression`, `type_descriptor` */
    children: (Child<Kind.Expression | "type_descriptor"> | Leaf | string)[];
    /** Prints the `_Alignas` keyword. */
    _Alignas?: boolean;
    /** Prints the `alignas` keyword. */
    alignas?: boolean;
  }
  /**
   * The input of `b.alignofExpression()`: a `alignof_expression`.
   *
   * ```text
   * (__alignof__ | __alignof | _alignof | alignof | _Alignof) ( ‹type› )
   * ```
   */
  export interface AlignofExpression {
    /** `type_descriptor` */
    type: Child<"type_descriptor">;
    /** Prints the `_Alignof` keyword. */
    _Alignof?: boolean;
    /** Prints the `__alignof` keyword. */
    __alignof?: boolean;
    /** Prints the `__alignof__` keyword. */
    __alignof__?: boolean;
    /** Prints the `_alignof` keyword. */
    _alignof?: boolean;
    /** Prints the `alignof` keyword. */
    alignof?: boolean;
  }
  /**
   * The input of `b.argumentList()`: a `argument_list`.
   *
   * ```text
   * ( [(expression | initializer_list | compound_statement) [, (expression | initializer_list | compound_statement)…]] )
   * ```
   */
  export interface ArgumentList {
    /** The children, in order. Each is one of `compound_statement`, `expression`, `initializer_list`, `preproc_defined` */
    children?: (
      | Child<"compound_statement" | Kind.Expression | "initializer_list" | "preproc_defined">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.arrayDeclarator()`: a `array_declarator`.
   *
   * ```text
   * ‹declarator› [ [(type_qualifier | static)…] [‹size›] ]
   * ```
   */
  export interface ArrayDeclarator {
    /** One of `_declarator`, `_field_declarator`, `_type_declarator` */
    declarator: Child<Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator> | Leaf | string;
    /** `expression`, or `*` */
    size?: Child<Kind.Expression> | Leaf | string | "*";
    /** The children, in order. Each is `type_qualifier` */
    children?: Child<"type_qualifier">[];
    /** Prints the `static` keyword. */
    static?: boolean;
  }
  /**
   * The input of `b.assignmentExpression()`: a `assignment_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface AssignmentExpression {
    /** `expression` */
    left: Child<Kind.Expression> | Leaf | string;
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
      | "^="
      | "and_eq"
      | "or_eq"
      | "xor_eq"
      | "|=";
    /** One of `expression`, `initializer_list`. Leave it out for an empty `initializer_list`. */
    right?: Child<Kind.Expression | "initializer_list"> | Leaf | string;
  }
  /**
   * The input of `b.attribute()`: a `attribute`.
   *
   * ```text
   * [‹prefix› ::] ‹name› [argument_list]
   * ```
   */
  export interface Attribute {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `identifier` */
    prefix?: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
  }
  /**
   * The input of `b.attributeDeclaration()`: a `attribute_declaration`.
   *
   * ```text
   * [[ attribute [, attribute…] ]]
   * ```
   */
  export interface AttributeDeclaration {
    /** The children, in order. Each is `attribute` */
    children: Child<"attribute">[];
  }
  /**
   * The input of `b.attributeSpecifier()`: a `attribute_specifier`.
   *
   * ```text
   * (__attribute__ | __attribute) ( argument_list )
   * ```
   */
  export interface AttributeSpecifier {
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
    /** Prints the `__attribute` keyword. */
    __attribute?: boolean;
    /** Prints the `__attribute__` keyword. */
    __attribute__?: boolean;
  }
  /**
   * The input of `b.attributedDeclarator()`: a `attributed_declarator`.
   *
   * ```text
   * attribute_declaration…
   * ```
   */
  export interface AttributedDeclarator {
    /** The children, in order. Each is one of `_declarator`, `_field_declarator`, `_type_declarator`, `attribute_declaration` */
    children: (
      | Child<
          Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator | "attribute_declaration"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.attributedStatement()`: a `attributed_statement`.
   *
   * ```text
   * attribute_declaration… statement
   * ```
   */
  export interface AttributedStatement {
    /** The children, in order. Each is one of `attribute_declaration`, `statement` */
    children: (Child<"attribute_declaration" | Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.baseClassClause()`: a `base_class_clause`.
   *
   * ```text
   * : [attribute_declaration…] [access_specifier | access_specifier [virtual] | virtual [access_specifier]] (type_identifier | template_type | …
   * ```
   */
  export interface BaseClassClause {
    /** The children, in order. Each is one of `access_specifier`, `attribute_declaration`, `qualified_identifier`, `template_type`, `type_identifier` */
    children: (
      | Child<
          | "access_specifier"
          | "attribute_declaration"
          | "qualified_identifier"
          | "template_type"
          | "type_identifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `...` keyword. */
    "..."?: boolean;
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.binaryExpression()`: a `binary_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface BinaryExpression {
    /** One of `expression`, `preproc_defined` */
    left: Child<Kind.Expression | "preproc_defined"> | Leaf | string;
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
      | "<=>"
      | "=="
      | ">"
      | ">="
      | ">>"
      | "^"
      | "and"
      | "bitand"
      | "bitor"
      | "not_eq"
      | "or"
      | "xor"
      | "|"
      | "||";
    /** One of `expression`, `preproc_defined` */
    right: Child<Kind.Expression | "preproc_defined"> | Leaf | string;
  }
  /**
   * The input of `b.bitfieldClause()`: a `bitfield_clause`.
   *
   * ```text
   * : expression
   * ```
   */
  export interface BitfieldClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.callExpression()`: a `call_expression`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   */
  export interface CallExpression {
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list">;
    /** One of `expression`, `primitive_type` */
    function: Child<Kind.Expression | "primitive_type"> | Leaf | string;
  }
  /**
   * The input of `b.caseStatement()`: a `case_statement`.
   *
   * ```text
   * (case ‹value› | default) : [(((attributed_statement | labeled_statement | compound_statement | expression_statement | if_statement | switch…
   * ```
   */
  export interface CaseStatement {
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `attributed_statement`, `break_statement`, `co_return_statement`, `co_yield_statement`, `compound_statement`, `continue_statement`, … */
    children?: (
      | Child<
          | "attributed_statement"
          | "break_statement"
          | "co_return_statement"
          | "co_yield_statement"
          | "compound_statement"
          | "continue_statement"
          | "declaration"
          | "do_statement"
          | "expression_statement"
          | "for_range_loop"
          | "for_statement"
          | "goto_statement"
          | "if_statement"
          | "labeled_statement"
          | "return_statement"
          | "seh_leave_statement"
          | "seh_try_statement"
          | "switch_statement"
          | "throw_statement"
          | "try_statement"
          | "type_definition"
          | "while_statement"
        >
      | Leaf
      | string
    )[];
    /** Prints the `default` keyword. */
    default?: boolean;
  }
  /**
   * The input of `b.castExpression()`: a `cast_expression`.
   *
   * ```text
   * ( ‹type› ) ‹value›
   * ```
   */
  export interface CastExpression {
    /** `type_descriptor` */
    type: Child<"type_descriptor">;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.catchClause()`: a `catch_clause`.
   *
   * ```text
   * catch ‹parameters› ‹body›
   * ```
   */
  export interface CatchClause {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
  }
  /**
   * The input of `b.charLiteral()`: a `char_literal`.
   *
   * ```text
   * (L' | u' | U' | u8' | ') (escape_sequence | character)… '
   * ```
   */
  export interface CharLiteral {
    /** The children, in order. Each is one of `character`, `escape_sequence` */
    children: (Child<"character" | "escape_sequence"> | Leaf | string)[];
    /** Prints the `L'` keyword. */
    "L'"?: boolean;
    /** Prints the `U'` keyword. */
    "U'"?: boolean;
    /** Prints the `u'` keyword. */
    "u'"?: boolean;
    /** Prints the `u8'` keyword. */
    "u8'"?: boolean;
  }
  /**
   * The input of `b.classSpecifier()`: a `class_specifier`.
   *
   * ```text
   * class [(attribute_specifier | alignas_qualifier)…] [ms_declspec_modifier] [attribute_declaration…] (‹name› | [‹name›] [virtual_specifier] […
   * ```
   */
  export interface ClassSpecifier {
    /** `field_declaration_list`. Leave it out for an empty `field_declaration_list`. */
    body?: Child<"field_declaration_list">;
    /** One of `qualified_identifier`, `template_type`, `type_identifier` */
    name?: Child<"qualified_identifier" | "template_type" | "type_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `alignas_qualifier`, `attribute_declaration`, `attribute_specifier`, `base_class_clause`, `ms_declspec_modifier`, `virtual_specifier` */
    children?: (
      | Child<
          | "alignas_qualifier"
          | "attribute_declaration"
          | "attribute_specifier"
          | "base_class_clause"
          | "ms_declspec_modifier"
          | "virtual_specifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.coAwaitExpression()`: a `co_await_expression`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   */
  export interface CoAwaitExpression {
    /** `expression` */
    argument: Child<Kind.Expression> | Leaf | string;
    /** `co_await` */
    operator: "co_await";
  }
  /**
   * The input of `b.coReturnStatement()`: a `co_return_statement`.
   *
   * ```text
   * co_return [expression] ;
   * ```
   */
  export interface CoReturnStatement {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.coYieldStatement()`: a `co_yield_statement`.
   *
   * ```text
   * co_yield expression ;
   * ```
   */
  export interface CoYieldStatement {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.commaExpression()`: a `comma_expression`.
   *
   * ```text
   * ‹left› , ‹right›
   * ```
   */
  export interface CommaExpression {
    /** `expression` */
    left: Child<Kind.Expression> | Leaf | string;
    /** One of `comma_expression`, `expression` */
    right: Child<"comma_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.compoundLiteralExpression()`: a `compound_literal_expression`.
   *
   * ```text
   * (( ‹type› ) ‹value› | ‹type› ‹value›)
   * ```
   */
  export interface CompoundLiteralExpression {
    /** One of `primitive_type`, `qualified_identifier`, `template_type`, `type_descriptor`, `type_identifier` */
    type:
      | Child<
          | "primitive_type"
          | "qualified_identifier"
          | "template_type"
          | "type_descriptor"
          | "type_identifier"
        >
      | Leaf
      | string;
    /** `initializer_list`. Leave it out for an empty `initializer_list`. */
    value?: Child<"initializer_list">;
  }
  /**
   * The input of `b.compoundRequirement()`: a `compound_requirement`.
   *
   * ```text
   * { expression } [noexcept] [trailing_return_type] ;
   * ```
   */
  export interface CompoundRequirement {
    /** The children, in order. Each is one of `expression`, `trailing_return_type` */
    children: (Child<Kind.Expression | "trailing_return_type"> | Leaf | string)[];
    /** Prints the `noexcept` keyword. */
    noexcept?: boolean;
  }
  /**
   * The input of `b.compoundStatement()`: a `compound_statement`.
   *
   * ```text
   * { [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_specifier ; | pre…
   * ```
   */
  export interface CompoundStatement {
    /** The children, in order. Each is one of `alias_declaration`, `concept_definition`, `declaration`, `function_definition`, `linkage_specification`, `namespace_alias_definition`, … */
    children?: (
      | Child<
          | "alias_declaration"
          | "concept_definition"
          | "declaration"
          | "function_definition"
          | "linkage_specification"
          | "namespace_alias_definition"
          | "namespace_definition"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "static_assert_declaration"
          | "template_declaration"
          | "template_instantiation"
          | "type_definition"
          | Kind.TypeSpecifier
          | "using_declaration"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.concatenatedString()`: a `concatenated_string`.
   *
   * ```text
   * (identifier | string_literal | raw_string_literal) (string_literal | raw_string_literal) [(identifier | string_literal | raw_string_literal…
   * ```
   */
  export interface ConcatenatedString {
    /** The children, in order. Each is one of `identifier`, `raw_string_literal`, `string_literal` */
    children: (Child<"identifier" | "raw_string_literal" | "string_literal"> | Leaf | string)[];
  }
  /**
   * The input of `b.conceptDefinition()`: a `concept_definition`.
   *
   * ```text
   * concept ‹name› = expression ;
   * ```
   */
  export interface ConceptDefinition {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.conditionClause()`: a `condition_clause`.
   *
   * ```text
   * ( [‹initializer›] ‹value› )
   * ```
   */
  export interface ConditionClause {
    /** `init_statement` */
    initializer?: Child<"init_statement">;
    /** One of `comma_expression`, `declaration`, `expression` */
    value: Child<"comma_expression" | "declaration" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.conditionalExpression()`: a `conditional_expression`.
   *
   * ```text
   * ‹condition› ? [‹consequence›] : ‹alternative›
   * ```
   */
  export interface ConditionalExpression {
    /** `expression` */
    alternative: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
    /** One of `comma_expression`, `expression` */
    consequence?: Child<"comma_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.constraintConjunction()`: a `constraint_conjunction`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface ConstraintConjunction {
    /** One of `constraint_conjunction`, `constraint_disjunction`, `expression`, `template_type`, `type_identifier`, or `(`, `)` */
    left: Many<
      | Child<
          | "constraint_conjunction"
          | "constraint_disjunction"
          | Kind.Expression
          | "template_type"
          | "type_identifier"
        >
      | Leaf
      | string
      | "("
      | ")"
    >;
    /** `&&`, `and` */
    operator: "&&" | "and";
    /** One of `constraint_conjunction`, `constraint_disjunction`, `expression`, `template_type`, `type_identifier`, or `(`, `)` */
    right: Many<
      | Child<
          | "constraint_conjunction"
          | "constraint_disjunction"
          | Kind.Expression
          | "template_type"
          | "type_identifier"
        >
      | Leaf
      | string
      | "("
      | ")"
    >;
  }
  /**
   * The input of `b.constraintDisjunction()`: a `constraint_disjunction`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface ConstraintDisjunction {
    /** One of `constraint_conjunction`, `constraint_disjunction`, `expression`, `template_type`, `type_identifier`, or `(`, `)` */
    left: Many<
      | Child<
          | "constraint_conjunction"
          | "constraint_disjunction"
          | Kind.Expression
          | "template_type"
          | "type_identifier"
        >
      | Leaf
      | string
      | "("
      | ")"
    >;
    /** `or`, `||` */
    operator: "or" | "||";
    /** One of `constraint_conjunction`, `constraint_disjunction`, `expression`, `template_type`, `type_identifier`, or `(`, `)` */
    right: Many<
      | Child<
          | "constraint_conjunction"
          | "constraint_disjunction"
          | Kind.Expression
          | "template_type"
          | "type_identifier"
        >
      | Leaf
      | string
      | "("
      | ")"
    >;
  }
  /**
   * The input of `b.declaration()`: a `declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   */
  export interface Declaration {
    /** One of `_declarator`, `gnu_asm_expression`, `init_declarator`, `operator_cast` */
    declarator: Many<
      | Child<Kind.Declarator | "gnu_asm_expression" | "init_declarator" | "operator_cast">
      | Leaf
      | string
    >;
    /** `expression` */
    defaultValue?: Child<Kind.Expression> | Leaf | string;
    /** `type_specifier` */
    type?: Child<Kind.TypeSpecifier> | Leaf | string;
    /** One of `expression`, `initializer_list`. Leave it out for an empty `initializer_list`. */
    value?: Child<Kind.Expression | "initializer_list"> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `explicit_function_specifier`, `ms_declspec_modifier`, `storage_class_specifier`, `type_qualifier` */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "explicit_function_specifier"
          | "ms_declspec_modifier"
          | "storage_class_specifier"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.declarationList()`: a `declaration_list`.
   *
   * ```text
   * { [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_specifier ; | pre…
   * ```
   */
  export interface DeclarationList {
    /** The children, in order. Each is one of `alias_declaration`, `concept_definition`, `declaration`, `function_definition`, `linkage_specification`, `namespace_alias_definition`, … */
    children?: (
      | Child<
          | "alias_declaration"
          | "concept_definition"
          | "declaration"
          | "function_definition"
          | "linkage_specification"
          | "namespace_alias_definition"
          | "namespace_definition"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "static_assert_declaration"
          | "template_declaration"
          | "template_instantiation"
          | "type_definition"
          | Kind.TypeSpecifier
          | "using_declaration"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.decltype()`: a `decltype`.
   *
   * ```text
   * decltype ( expression )
   * ```
   */
  export interface Decltype {
    /** The children, in order. Each is one of `auto`, `expression` */
    children: (Child<"auto" | Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.deleteExpression()`: a `delete_expression`.
   *
   * ```text
   * [::] delete [[ ]] expression
   * ```
   */
  export interface DeleteExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.dependentName()`: a `dependent_name`.
   *
   * ```text
   * dependent_field_identifier
   * ```
   */
  export interface DependentName {
    /** The children, in order. Each is one of `template_function`, `template_method`, `template_type` */
    children: Child<"template_function" | "template_method" | "template_type">[];
  }
  /**
   * The input of `b.dependentType()`: a `dependent_type`.
   *
   * ```text
   * typename type_specifier
   * ```
   */
  export interface DependentType {
    /** The children, in order. Each is `type_specifier` */
    children: (Child<Kind.TypeSpecifier> | Leaf | string)[];
  }
  /**
   * The input of `b.destructorName()`: a `destructor_name`.
   *
   * ```text
   * ~ identifier
   * ```
   */
  export interface DestructorName {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.doStatement()`: a `do_statement`.
   *
   * ```text
   * do ‹body› while ‹condition› ;
   * ```
   */
  export interface DoStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** One of `parenthesized_expression`, `comma_expression`, `compound_statement`, `expression`, `preproc_defined` */
    condition:
      | Child<
          | "parenthesized_expression"
          | "comma_expression"
          | "compound_statement"
          | Kind.Expression
          | "preproc_defined"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.elseClause()`: a `else_clause`.
   *
   * ```text
   * else statement
   * ```
   */
  export interface ElseClause {
    /** The children, in order. Each is `statement` */
    children: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.enumSpecifier()`: a `enum_specifier`.
   *
   * ```text
   * enum [class | struct] (‹name› [: ‹base›] [‹body›] | ‹body›) [attribute_specifier]
   * ```
   */
  export interface EnumSpecifier {
    /** One of `primitive_type`, `qualified_identifier`, `sized_type_specifier`, `type_identifier` */
    base?:
      | Child<
          "primitive_type" | "qualified_identifier" | "sized_type_specifier" | "type_identifier"
        >
      | Leaf
      | string;
    /** `enumerator_list`. Leave it out for an empty `enumerator_list`. */
    body?: Child<"enumerator_list">;
    /** One of `qualified_identifier`, `template_type`, `type_identifier` */
    name?: Child<"qualified_identifier" | "template_type" | "type_identifier"> | Leaf | string;
    /** The children, in order. Each is `attribute_specifier` */
    children?: Child<"attribute_specifier">[];
    /** Prints the `class` keyword. */
    class?: boolean;
    /** Prints the `struct` keyword. */
    struct?: boolean;
  }
  /**
   * The input of `b.enumerator()`: a `enumerator`.
   *
   * ```text
   * ‹name› [= ‹value›]
   * ```
   */
  export interface Enumerator {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.enumeratorList()`: a `enumerator_list`.
   *
   * ```text
   * { [(enumerator , | preproc_if | preproc_ifdef | preproc_call ,)…] [enumerator | preproc_if | preproc_ifdef | preproc_call] }
   * ```
   */
  export interface EnumeratorList {
    /** The children, in order. Each is one of `enumerator`, `preproc_call`, `preproc_if`, `preproc_ifdef` */
    children?: Child<"enumerator" | "preproc_call" | "preproc_if" | "preproc_ifdef">[];
  }
  /**
   * The input of `b.explicitFunctionSpecifier()`: a `explicit_function_specifier`.
   *
   * ```text
   * (explicit | explicit ( expression ))
   * ```
   */
  export interface ExplicitFunctionSpecifier {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `explicit` keyword. */
    explicit?: boolean;
  }
  /**
   * The input of `b.expressionStatement()`: a `expression_statement`.
   *
   * ```text
   * [expression | comma_expression] ;
   * ```
   */
  export interface ExpressionStatement {
    /** The children, in order. Each is one of `comma_expression`, `expression` */
    children?: (Child<"comma_expression" | Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.extensionExpression()`: a `extension_expression`.
   *
   * ```text
   * __extension__ expression
   * ```
   */
  export interface ExtensionExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.fieldDeclaration()`: a `field_declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   */
  export interface FieldDeclaration {
    /** `_field_declarator` */
    declarator?: Many<Child<Kind.FieldDeclarator> | Leaf | string>;
    /** One of `expression`, `initializer_list`. Leave it out for an empty `initializer_list`. */
    defaultValue?: Many<Child<Kind.Expression | "initializer_list"> | Leaf | string>;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `bitfield_clause`, `ms_declspec_modifier`, `storage_class_specifier`, `type_qualifier` */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "bitfield_clause"
          | "ms_declspec_modifier"
          | "storage_class_specifier"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.fieldDeclarationList()`: a `field_declaration_list`.
   *
   * ```text
   * { [((field_declaration | preproc_def | preproc_function_def | preproc_call | preproc_if | preproc_ifdef) | template_declaration | function_…
   * ```
   */
  export interface FieldDeclarationList {
    /** The children, in order. Each is one of `access_specifier`, `alias_declaration`, `declaration`, `field_declaration`, `friend_declaration`, `function_definition`, … */
    children?: (
      | Child<
          | "access_specifier"
          | "alias_declaration"
          | "declaration"
          | "field_declaration"
          | "friend_declaration"
          | "function_definition"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "static_assert_declaration"
          | "template_declaration"
          | "type_definition"
          | "using_declaration"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.fieldDesignator()`: a `field_designator`.
   *
   * ```text
   * . field_identifier
   * ```
   */
  export interface FieldDesignator {
    /** The children, in order. Each is `field_identifier` */
    children: (Child<"field_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.fieldExpression()`: a `field_expression`.
   *
   * ```text
   * ‹argument› ‹operator› ‹field›
   * ```
   */
  export interface FieldExpression {
    /** `expression` */
    argument: Child<Kind.Expression> | Leaf | string;
    /** One of `dependent_name`, `destructor_name`, `field_identifier`, `qualified_identifier`, `template_method` */
    field:
      | Child<
          | "dependent_name"
          | "destructor_name"
          | "field_identifier"
          | "qualified_identifier"
          | "template_method"
        >
      | Leaf
      | string;
    /** `->`, `.`, `.*` */
    operator: "->" | "." | ".*";
  }
  /**
   * The input of `b.fieldInitializer()`: a `field_initializer`.
   *
   * ```text
   * (field_identifier | template_method | qualified_identifier) (initializer_list | argument_list) [...]
   * ```
   */
  export interface FieldInitializer {
    /** The children, in order. Each is one of `argument_list`, `field_identifier`, `initializer_list`, `qualified_identifier`, `template_method` */
    children?: (
      | Child<
          | "argument_list"
          | "field_identifier"
          | "initializer_list"
          | "qualified_identifier"
          | "template_method"
        >
      | Leaf
      | string
    )[];
    /** Prints the `...` keyword. */
    "..."?: boolean;
  }
  /**
   * The input of `b.fieldInitializerList()`: a `field_initializer_list`.
   *
   * ```text
   * : field_initializer [, field_initializer…]
   * ```
   */
  export interface FieldInitializerList {
    /** The children, in order. Each is `field_initializer` */
    children: Child<"field_initializer">[];
  }
  /**
   * The input of `b.foldExpression()`: a `fold_expression`.
   *
   * ```text
   * ( (‹left› ‹operator› ‹right› | ‹left› (‹operator› ... + | ‹operator› ... - | ‹operator› ... * | ‹operator› ... / | ‹operator› ... % | ‹oper…
   * ```
   */
  export interface FoldExpression {
    /** `expression`, or `...` */
    left: Child<Kind.Expression> | Leaf | string | "...";
    /** `!=`, `%`, `%=`, `&`, `&&`, `&=`, … */
    operator:
      | "!="
      | "%"
      | "%="
      | "&"
      | "&&"
      | "&="
      | "*"
      | "*="
      | "+"
      | "+="
      | ","
      | "-"
      | "-="
      | "->*"
      | ".*"
      | "/"
      | "/="
      | "<"
      | "<<"
      | "<<="
      | "<="
      | "="
      | "=="
      | ">"
      | ">="
      | ">>"
      | ">>="
      | "^"
      | "^="
      | "and"
      | "bitand"
      | "bitor"
      | "not_eq"
      | "or"
      | "xor"
      | "|"
      | "|="
      | "||";
    /** `expression`, or `...` */
    right: Child<Kind.Expression> | Leaf | string | "...";
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `...` keyword. */
    "..."?: boolean;
    /** Prints the `and` keyword. */
    and?: boolean;
    /** Prints the `bitand` keyword. */
    bitand?: boolean;
    /** Prints the `bitor` keyword. */
    bitor?: boolean;
    /** Prints the `not_eq` keyword. */
    not_eq?: boolean;
    /** Prints the `or` keyword. */
    or?: boolean;
    /** Prints the `xor` keyword. */
    xor?: boolean;
  }
  /**
   * The input of `b.forRangeLoop()`: a `for_range_loop`.
   *
   * ```text
   * for ( [‹initializer›] [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | v…
   * ```
   */
  export interface ForRangeLoop {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `_declarator` */
    declarator: Child<Kind.Declarator> | Leaf | string;
    /** `init_statement` */
    initializer?: Child<"init_statement">;
    /** One of `expression`, `initializer_list`. Leave it out for an empty `initializer_list`. */
    right?: Child<Kind.Expression | "initializer_list"> | Leaf | string;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `ms_declspec_modifier`, `storage_class_specifier`, `type_qualifier` */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "ms_declspec_modifier"
          | "storage_class_specifier"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.forStatement()`: a `for_statement`.
   *
   * ```text
   * for ( (‹initializer› | [‹initializer›] ;) [‹condition›] ; [‹update›] ) ‹body›
   * ```
   */
  export interface ForStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** One of `comma_expression`, `expression` */
    condition?: Child<"comma_expression" | Kind.Expression> | Leaf | string;
    /** One of `comma_expression`, `declaration`, `expression` */
    initializer?: Child<"comma_expression" | "declaration" | Kind.Expression> | Leaf | string;
    /** One of `comma_expression`, `expression` */
    update?: Child<"comma_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.friendDeclaration()`: a `friend_declaration`.
   *
   * ```text
   * [constexpr] friend (declaration | function_definition | [class | struct | union] (type_identifier | template_type | qualified_identifier) ;)
   * ```
   */
  export interface FriendDeclaration {
    /** The children, in order. Each is one of `declaration`, `function_definition`, `qualified_identifier`, `template_type`, `type_identifier` */
    children: (
      | Child<
          | "declaration"
          | "function_definition"
          | "qualified_identifier"
          | "template_type"
          | "type_identifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `class` keyword. */
    class?: boolean;
    /** Prints the `constexpr` keyword. */
    constexpr?: boolean;
    /** Prints the `struct` keyword. */
    struct?: boolean;
    /** Prints the `union` keyword. */
    union?: boolean;
  }
  /**
   * The input of `b.functionDeclarator()`: a `function_declarator`.
   *
   * ```text
   * ‹declarator› ‹parameters› [attribute_specifier… [type_qualifier…] | [attribute_specifier…] type_qualifier…] [ref_qualifier] [noexcept | thr…
   * ```
   */
  export interface FunctionDeclarator {
    /** One of `_declarator`, `_field_declarator`, `_type_declarator` */
    declarator: Child<Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `gnu_asm_expression`, `noexcept`, `ref_qualifier`, `requires_clause`, … */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "gnu_asm_expression"
          | "noexcept"
          | "ref_qualifier"
          | "requires_clause"
          | "throw_specifier"
          | "trailing_return_type"
          | "type_qualifier"
          | "virtual_specifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.functionDefinition()`: a `function_definition`.
   *
   * ```text
   * [ms_call_modifier] [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virt…
   * ```
   */
  export interface FunctionDefinition {
    /** One of `compound_statement`, `try_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement" | "try_statement">;
    /** One of `_declarator`, `_field_declarator`, `operator_cast` */
    declarator: Child<Kind.Declarator | Kind.FieldDeclarator | "operator_cast"> | Leaf | string;
    /** `type_specifier` */
    type?: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `default_method_clause`, `delete_method_clause`, `explicit_function_specifier`, `field_initializer_list`, … */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "default_method_clause"
          | "delete_method_clause"
          | "explicit_function_specifier"
          | "field_initializer_list"
          | "ms_call_modifier"
          | "ms_declspec_modifier"
          | "pure_virtual_clause"
          | "storage_class_specifier"
          | "try_statement"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.genericExpression()`: a `generic_expression`.
   *
   * ```text
   * _Generic ( expression , type_descriptor : expression [, type_descriptor : expression…] )
   * ```
   */
  export interface GenericExpression {
    /** The children, in order. Each is one of `expression`, `type_descriptor` */
    children: (Child<Kind.Expression | "type_descriptor"> | Leaf | string)[];
  }
  /**
   * The input of `b.gnuAsmClobberList()`: a `gnu_asm_clobber_list`.
   *
   * ```text
   * : [‹register› [, ‹register›…]]
   * ```
   */
  export interface GnuAsmClobberList {
    /** One of `concatenated_string`, `raw_string_literal`, `string_literal` */
    register?: Many<Child<"concatenated_string" | "raw_string_literal" | "string_literal">>;
  }
  /**
   * The input of `b.gnuAsmExpression()`: a `gnu_asm_expression`.
   *
   * ```text
   * (asm | __asm__ | __asm) [gnu_asm_qualifier…] ( ‹assemblyCode› [‹outputOperands› [‹inputOperands› [‹clobbers› [‹gotoLabels›]]]] )
   * ```
   */
  export interface GnuAsmExpression {
    /** One of `concatenated_string`, `raw_string_literal`, `string_literal` */
    assemblyCode: Child<"concatenated_string" | "raw_string_literal" | "string_literal">;
    /** `gnu_asm_clobber_list` */
    clobbers?: Child<"gnu_asm_clobber_list">;
    /** `gnu_asm_goto_list` */
    gotoLabels?: Child<"gnu_asm_goto_list">;
    /** `gnu_asm_input_operand_list` */
    inputOperands?: Child<"gnu_asm_input_operand_list">;
    /** `gnu_asm_output_operand_list` */
    outputOperands?: Child<"gnu_asm_output_operand_list">;
    /** The children, in order. Each is `gnu_asm_qualifier` */
    children?: (Child<"gnu_asm_qualifier"> | Leaf | string)[];
    /** Prints the `__asm` keyword. */
    __asm?: boolean;
    /** Prints the `__asm__` keyword. */
    __asm__?: boolean;
    /** Prints the `asm` keyword. */
    asm?: boolean;
  }
  /**
   * The input of `b.gnuAsmGotoList()`: a `gnu_asm_goto_list`.
   *
   * ```text
   * : [‹label› [, ‹label›…]]
   * ```
   */
  export interface GnuAsmGotoList {
    /** `identifier` */
    label?: Many<Child<"identifier"> | Leaf | string>;
  }
  /**
   * The input of `b.gnuAsmInputOperand()`: a `gnu_asm_input_operand`.
   *
   * ```text
   * [[ ‹symbol› ]] ‹constraint› ( ‹value› )
   * ```
   */
  export interface GnuAsmInputOperand {
    /** `string_literal` */
    constraint: Child<"string_literal">;
    /** `identifier` */
    symbol?: Child<"identifier"> | Leaf | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.gnuAsmInputOperandList()`: a `gnu_asm_input_operand_list`.
   *
   * ```text
   * : [‹operand› [, ‹operand›…]]
   * ```
   */
  export interface GnuAsmInputOperandList {
    /** `gnu_asm_input_operand` */
    operand?: Many<Child<"gnu_asm_input_operand">>;
  }
  /**
   * The input of `b.gnuAsmOutputOperand()`: a `gnu_asm_output_operand`.
   *
   * ```text
   * [[ ‹symbol› ]] ‹constraint› ( ‹value› )
   * ```
   */
  export interface GnuAsmOutputOperand {
    /** `string_literal` */
    constraint: Child<"string_literal">;
    /** `identifier` */
    symbol?: Child<"identifier"> | Leaf | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.gnuAsmOutputOperandList()`: a `gnu_asm_output_operand_list`.
   *
   * ```text
   * : [‹operand› [, ‹operand›…]]
   * ```
   */
  export interface GnuAsmOutputOperandList {
    /** `gnu_asm_output_operand` */
    operand?: Many<Child<"gnu_asm_output_operand">>;
  }
  /**
   * The input of `b.gotoStatement()`: a `goto_statement`.
   *
   * ```text
   * goto ‹label› ;
   * ```
   */
  export interface GotoStatement {
    /** `statement_identifier` */
    label: Child<"statement_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.ifStatement()`: a `if_statement`.
   *
   * ```text
   * if [constexpr] ‹condition› ‹consequence› [‹alternative›]
   * ```
   */
  export interface IfStatement {
    /** `else_clause` */
    alternative?: Child<"else_clause">;
    /** `condition_clause` */
    condition: Child<"condition_clause">;
    /** `statement` */
    consequence: Child<Kind.Statement> | Leaf | string;
    /** Prints the `constexpr` keyword. */
    constexpr?: boolean;
  }
  /**
   * The input of `b.initDeclarator()`: a `init_declarator`.
   *
   * ```text
   * (‹declarator› = ‹value› | ‹declarator› ‹value›)
   * ```
   */
  export interface InitDeclarator {
    /** `_declarator` */
    declarator: Child<Kind.Declarator> | Leaf | string;
    /** One of `argument_list`, `expression`, `initializer_list`. Leave it out for an empty `argument_list`. */
    value?: Child<"argument_list" | Kind.Expression | "initializer_list"> | Leaf | string;
  }
  /**
   * The input of `b.initStatement()`: a `init_statement`.
   *
   * ```text
   * (alias_declaration | type_definition | declaration | expression_statement)
   * ```
   */
  export interface InitStatement {
    /** The children, in order. Each is one of `alias_declaration`, `declaration`, `expression_statement`, `type_definition` */
    children: Child<
      "alias_declaration" | "declaration" | "expression_statement" | "type_definition"
    >[];
  }
  /**
   * The input of `b.initializerList()`: a `initializer_list`.
   *
   * ```text
   * { [(initializer_pair | expression | initializer_list) [, (initializer_pair | expression | initializer_list)…]] [,] }
   * ```
   */
  export interface InitializerList {
    /** The children, in order. Each is one of `expression`, `initializer_list`, `initializer_pair` */
    children?: (Child<Kind.Expression | "initializer_list" | "initializer_pair"> | Leaf | string)[];
  }
  /**
   * The input of `b.initializerPair()`: a `initializer_pair`.
   *
   * ```text
   * (‹designator› = ‹value› | ‹designator› : ‹value›)
   * ```
   */
  export interface InitializerPair {
    /** One of `field_designator`, `field_identifier`, `subscript_designator`, `subscript_range_designator` */
    designator: Many<
      | Child<
          | "field_designator"
          | "field_identifier"
          | "subscript_designator"
          | "subscript_range_designator"
        >
      | Leaf
      | string
    >;
    /** One of `expression`, `initializer_list`. Leave it out for an empty `initializer_list`. */
    value?: Child<Kind.Expression | "initializer_list"> | Leaf | string;
  }
  /**
   * The input of `b.labeledStatement()`: a `labeled_statement`.
   *
   * ```text
   * ‹label› : (declaration | statement)
   * ```
   */
  export interface LabeledStatement {
    /** `statement_identifier` */
    label: Child<"statement_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `declaration`, `statement` */
    children: (Child<"declaration" | Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.lambdaCaptureInitializer()`: a `lambda_capture_initializer`.
   *
   * ```text
   * [&] [...] ‹left› = ‹right›
   * ```
   */
  export interface LambdaCaptureInitializer {
    /** `identifier` */
    left: Child<"identifier"> | Leaf | string;
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
    /** Prints the `...` keyword. */
    "..."?: boolean;
  }
  /**
   * The input of `b.lambdaCaptureSpecifier()`: a `lambda_capture_specifier`.
   *
   * ```text
   * [ (lambda_default_capture | [([*] this | [&] (identifier | qualified_identifier | parameter_pack_expansion) | lambda_capture_initializer) […
   * ```
   */
  export interface LambdaCaptureSpecifier {
    /** The children, in order. Each is one of `identifier`, `lambda_capture_initializer`, `lambda_default_capture`, `parameter_pack_expansion`, `qualified_identifier`, `this` */
    children?: (
      | Child<
          | "identifier"
          | "lambda_capture_initializer"
          | "lambda_default_capture"
          | "parameter_pack_expansion"
          | "qualified_identifier"
          | "this"
        >
      | Leaf
      | string
    )[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
  }
  /**
   * The input of `b.lambdaExpression()`: a `lambda_expression`.
   *
   * ```text
   * ‹captures› [‹templateParameters› [‹constraint›]] [‹declarator›] ‹body›
   * ```
   */
  export interface LambdaExpression {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** `lambda_capture_specifier`. Leave it out for an empty `lambda_capture_specifier`. */
    captures?: Child<"lambda_capture_specifier">;
    /** `requires_clause` */
    constraint?: Child<"requires_clause">;
    /** `abstract_function_declarator` */
    declarator?: Child<"abstract_function_declarator">;
    /** `template_parameter_list`. Leave it out for an empty `template_parameter_list`. */
    templateParameters?: Child<"template_parameter_list">;
  }
  /**
   * The input of `b.linkageSpecification()`: a `linkage_specification`.
   *
   * ```text
   * extern ‹value› ‹body›
   * ```
   */
  export interface LinkageSpecification {
    /** One of `declaration`, `declaration_list`, `function_definition`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration" | "declaration_list" | "function_definition">;
    /** `string_literal` */
    value: Child<"string_literal">;
  }
  /**
   * The input of `b.msBasedModifier()`: a `ms_based_modifier`.
   *
   * ```text
   * __based argument_list
   * ```
   */
  export interface MsBasedModifier {
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
  }
  /**
   * The input of `b.msDeclspecModifier()`: a `ms_declspec_modifier`.
   *
   * ```text
   * __declspec ( identifier )
   * ```
   */
  export interface MsDeclspecModifier {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.msPointerModifier()`: a `ms_pointer_modifier`.
   *
   * ```text
   * (ms_unaligned_ptr_modifier | ms_restrict_modifier | ms_unsigned_ptr_modifier | ms_signed_ptr_modifier)
   * ```
   */
  export interface MsPointerModifier {
    /** The children, in order. Each is one of `ms_restrict_modifier`, `ms_signed_ptr_modifier`, `ms_unaligned_ptr_modifier`, `ms_unsigned_ptr_modifier` */
    children: (
      | Child<
          | "ms_restrict_modifier"
          | "ms_signed_ptr_modifier"
          | "ms_unaligned_ptr_modifier"
          | "ms_unsigned_ptr_modifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.namespaceAliasDefinition()`: a `namespace_alias_definition`.
   *
   * ```text
   * namespace ‹name› = (namespace_identifier | nested_namespace_specifier) ;
   * ```
   */
  export interface NamespaceAliasDefinition {
    /** `namespace_identifier` */
    name: Child<"namespace_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `namespace_identifier`, `nested_namespace_specifier` */
    children: (Child<"namespace_identifier" | "nested_namespace_specifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.namespaceDefinition()`: a `namespace_definition`.
   *
   * ```text
   * [inline] namespace [attribute_declaration] [‹name›] ‹body›
   * ```
   */
  export interface NamespaceDefinition {
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** One of `namespace_identifier`, `nested_namespace_specifier` */
    name?: Child<"namespace_identifier" | "nested_namespace_specifier"> | Leaf | string;
    /** The children, in order. Each is `attribute_declaration` */
    children?: Child<"attribute_declaration">[];
    /** Prints the `inline` keyword. */
    inline?: boolean;
  }
  /**
   * The input of `b.nestedNamespaceSpecifier()`: a `nested_namespace_specifier`.
   *
   * ```text
   * [[inline] namespace_identifier] :: (nested_namespace_specifier | [inline] namespace_identifier)
   * ```
   */
  export interface NestedNamespaceSpecifier {
    /** The children, in order. Each is one of `namespace_identifier`, `nested_namespace_specifier` */
    children?: (Child<"namespace_identifier" | "nested_namespace_specifier"> | Leaf | string)[];
    /** Prints the `inline` keyword. */
    inline?: boolean;
  }
  /**
   * The input of `b.newDeclarator()`: a `new_declarator`.
   *
   * ```text
   * [ ‹length› ] [new_declarator]
   * ```
   */
  export interface NewDeclarator {
    /** `expression` */
    length: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `new_declarator` */
    children?: Child<"new_declarator">[];
  }
  /**
   * The input of `b.newExpression()`: a `new_expression`.
   *
   * ```text
   * [::] new [‹placement›] ‹type› [‹declarator›] [‹arguments›]
   * ```
   */
  export interface NewExpression {
    /** One of `argument_list`, `initializer_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list" | "initializer_list">;
    /** `new_declarator` */
    declarator?: Child<"new_declarator">;
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    placement?: Child<"argument_list">;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
  }
  /**
   * The input of `b.noexcept()`: a `noexcept`.
   *
   * ```text
   * noexcept [ [expression] ]
   * ```
   */
  export interface Noexcept {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.offsetofExpression()`: a `offsetof_expression`.
   *
   * ```text
   * offsetof ( ‹type› , ‹member› )
   * ```
   */
  export interface OffsetofExpression {
    /** `field_identifier` */
    member: Child<"field_identifier"> | Leaf | string;
    /** `type_descriptor` */
    type: Child<"type_descriptor">;
  }
  /**
   * The input of `b.operatorCast()`: a `operator_cast`.
   *
   * ```text
   * operator [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹ty…
   * ```
   */
  export interface OperatorCast {
    /** `_abstract_declarator` */
    declarator: Child<Kind.AbstractDeclarator>;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `ms_declspec_modifier`, `storage_class_specifier`, `type_qualifier` */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "ms_declspec_modifier"
          | "storage_class_specifier"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.operatorName()`: a `operator_name`.
   *
   * ```text
   * operator (co_await | + | - | * | / | % | ^ | & | | | ~ | ! | = | < | > | += | -= | *= | /= | %= | ^= | &= | |= | << | >> | >>= | <<= | == |…
   * ```
   */
  export interface OperatorName {
    /** The children, in order. Each is `identifier` */
    children?: (Child<"identifier"> | Leaf | string)[];
    /** Prints the `!` keyword. */
    "!"?: boolean;
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `and` keyword. */
    and?: boolean;
    /** Prints the `and_eq` keyword. */
    and_eq?: boolean;
    /** Prints the `bitand` keyword. */
    bitand?: boolean;
    /** Prints the `bitor` keyword. */
    bitor?: boolean;
    /** Prints the `co_await` keyword. */
    co_await?: boolean;
    /** Prints the `compl` keyword. */
    compl?: boolean;
    /** Prints the `new []` keyword. */
    "new []"?: boolean;
    /** Prints the `not` keyword. */
    not?: boolean;
    /** Prints the `not_eq` keyword. */
    not_eq?: boolean;
    /** Prints the `or` keyword. */
    or?: boolean;
    /** Prints the `or_eq` keyword. */
    or_eq?: boolean;
    /** Prints the `xor` keyword. */
    xor?: boolean;
    /** Prints the `xor_eq` keyword. */
    xor_eq?: boolean;
  }
  /**
   * The input of `b.optionalParameterDeclaration()`: a `optional_parameter_declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   */
  export interface OptionalParameterDeclaration {
    /** One of `_declarator`, `abstract_reference_declarator` */
    declarator?: Child<Kind.Declarator | "abstract_reference_declarator"> | Leaf | string;
    /** `expression` */
    defaultValue: Child<Kind.Expression> | Leaf | string;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `ms_declspec_modifier`, `storage_class_specifier`, `type_qualifier` */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "ms_declspec_modifier"
          | "storage_class_specifier"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.optionalTypeParameterDeclaration()`: a `optional_type_parameter_declaration`.
   *
   * ```text
   * (typename | class) [‹name›] = ‹defaultType›
   * ```
   */
  export interface OptionalTypeParameterDeclaration {
    /** `type_specifier` */
    defaultType: Child<Kind.TypeSpecifier> | Leaf | string;
    /** `type_identifier` */
    name?: Child<"type_identifier"> | Leaf | string;
    /** Prints the `class` keyword. */
    class?: boolean;
    /** Prints the `typename` keyword. */
    typename?: boolean;
  }
  /**
   * The input of `b.parameterDeclaration()`: a `parameter_declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   */
  export interface ParameterDeclaration {
    /** One of `_abstract_declarator`, `_declarator` */
    declarator?: Child<Kind.AbstractDeclarator | Kind.Declarator> | Leaf | string;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `ms_declspec_modifier`, `storage_class_specifier`, `type_qualifier` */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "ms_declspec_modifier"
          | "storage_class_specifier"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.parameterList()`: a `parameter_list`.
   *
   * ```text
   * ( [(parameter_declaration | optional_parameter_declaration | variadic_parameter_declaration | ...) [, (parameter_declaration | optional_par…
   * ```
   */
  export interface ParameterList {
    /** The children, in order. Each is one of `optional_parameter_declaration`, `parameter_declaration`, `variadic_parameter_declaration` */
    children?: Child<
      "optional_parameter_declaration" | "parameter_declaration" | "variadic_parameter_declaration"
    >[];
    /** Prints the `...` keyword. */
    "..."?: boolean;
  }
  /**
   * The input of `b.parameterPackExpansion()`: a `parameter_pack_expansion`.
   *
   * ```text
   * ‹pattern› ...
   * ```
   */
  export interface ParameterPackExpansion {
    /** One of `expression`, `type_descriptor` */
    pattern: Child<Kind.Expression | "type_descriptor"> | Leaf | string;
  }
  /**
   * The input of `b.parenthesizedDeclarator()`: a `parenthesized_declarator`.
   *
   * ```text
   * ( [ms_call_modifier] )
   * ```
   */
  export interface ParenthesizedDeclarator {
    /** The children, in order. Each is one of `_declarator`, `_field_declarator`, `_type_declarator`, `ms_call_modifier` */
    children: (
      | Child<Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator | "ms_call_modifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.parenthesizedExpression()`: a `parenthesized_expression`.
   *
   * ```text
   * (( (expression | comma_expression | compound_statement) ) | ( assignment_expression ))
   * ```
   */
  export interface ParenthesizedExpression {
    /** The children, in order. Each is one of `comma_expression`, `compound_statement`, `expression`, `preproc_defined` */
    children?: (
      | Child<"comma_expression" | "compound_statement" | Kind.Expression | "preproc_defined">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.placeholderTypeSpecifier()`: a `placeholder_type_specifier`.
   *
   * ```text
   * [‹constraint›] (auto | decltype)
   * ```
   */
  export interface PlaceholderTypeSpecifier {
    /** `type_specifier` */
    constraint?: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `auto`, `decltype` */
    children: (Child<"auto" | "decltype"> | Leaf | string)[];
  }
  /**
   * The input of `b.pointerDeclarator()`: a `pointer_declarator`.
   *
   * ```text
   * [ms_based_modifier] * [ms_pointer_modifier…] [type_qualifier…] ‹declarator›
   * ```
   */
  export interface PointerDeclarator {
    /** One of `_declarator`, `_field_declarator`, `_type_declarator` */
    declarator: Child<Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator> | Leaf | string;
    /** The children, in order. Each is one of `ms_based_modifier`, `ms_pointer_modifier`, `type_qualifier` */
    children?: Child<"ms_based_modifier" | "ms_pointer_modifier" | "type_qualifier">[];
  }
  /**
   * The input of `b.pointerExpression()`: a `pointer_expression`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   */
  export interface PointerExpression {
    /** `expression` */
    argument: Child<Kind.Expression> | Leaf | string;
    /** `&`, `*` */
    operator: "&" | "*";
  }
  /**
   * The input of `b.pointerTypeDeclarator()`: a `pointer_type_declarator`.
   *
   * ```text
   * [ms_based_modifier] * [ms_pointer_modifier…] [type_qualifier…] ‹declarator›
   * ```
   */
  export interface PointerTypeDeclarator {
    /** `_type_declarator` */
    declarator: Child<Kind.TypeDeclarator> | Leaf | string;
    /** The children, in order. Each is one of `ms_based_modifier`, `ms_pointer_modifier`, `type_qualifier` */
    children?: Child<"ms_based_modifier" | "ms_pointer_modifier" | "type_qualifier">[];
  }
  /**
   * The input of `b.preprocCall()`: a `preproc_call`.
   *
   * ```text
   * ‹directive› [‹argument›] ‹text›
   * ```
   */
  export interface PreprocCall {
    /** `preproc_arg` */
    argument?: Child<"preproc_arg"> | Leaf | string;
    /** `preproc_directive` */
    directive: Child<"preproc_directive"> | Leaf | string;
  }
  /**
   * The input of `b.preprocDef()`: a `preproc_def`.
   *
   * ```text
   * #define ‹name› [‹value›] ‹text›
   * ```
   */
  export interface PreprocDef {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `preproc_arg` */
    value?: Child<"preproc_arg"> | Leaf | string;
  }
  /**
   * The input of `b.preprocDefined()`: a `preproc_defined`.
   *
   * ```text
   * (defined ( identifier ) | defined identifier)
   * ```
   */
  export interface PreprocDefined {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
    /** Prints the `defined` keyword. */
    defined?: boolean;
  }
  /**
   * The input of `b.preprocElif()`: a `preproc_elif`.
   *
   * ```text
   * #elif ‹condition› [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_s…
   * ```
   */
  export interface PreprocElif {
    /** One of `preproc_elif`, `preproc_elifdef`, `preproc_else` */
    alternative?: Child<"preproc_elif" | "preproc_elifdef" | "preproc_else">;
    /** One of `binary_expression`, `call_expression`, `char_literal`, `identifier`, `number_literal`, `parenthesized_expression`, … */
    condition:
      | Child<
          | "binary_expression"
          | "call_expression"
          | "char_literal"
          | "identifier"
          | "number_literal"
          | "parenthesized_expression"
          | "comma_expression"
          | "compound_statement"
          | Kind.Expression
          | "preproc_defined"
          | "unary_expression"
        >
      | Leaf
      | string;
    /** The children, in order. Each is one of `access_specifier`, `alias_declaration`, `concept_definition`, `declaration`, `enumerator`, `field_declaration`, … */
    children?: (
      | Child<
          | "access_specifier"
          | "alias_declaration"
          | "concept_definition"
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "friend_declaration"
          | "function_definition"
          | "linkage_specification"
          | "namespace_alias_definition"
          | "namespace_definition"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "static_assert_declaration"
          | "template_declaration"
          | "template_instantiation"
          | "type_definition"
          | Kind.TypeSpecifier
          | "using_declaration"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.preprocElifdef()`: a `preproc_elifdef`.
   *
   * ```text
   * (#elifdef | #elifndef) ‹name› [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definit…
   * ```
   */
  export interface PreprocElifdef {
    /** One of `preproc_elif`, `preproc_elifdef`, `preproc_else` */
    alternative?: Child<"preproc_elif" | "preproc_elifdef" | "preproc_else">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `access_specifier`, `alias_declaration`, `concept_definition`, `declaration`, `enumerator`, `field_declaration`, … */
    children?: (
      | Child<
          | "access_specifier"
          | "alias_declaration"
          | "concept_definition"
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "friend_declaration"
          | "function_definition"
          | "linkage_specification"
          | "namespace_alias_definition"
          | "namespace_definition"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "static_assert_declaration"
          | "template_declaration"
          | "template_instantiation"
          | "type_definition"
          | Kind.TypeSpecifier
          | "using_declaration"
        >
      | Leaf
      | string
    )[];
    /** Prints the `#elifdef` keyword. */
    "#elifdef"?: boolean;
    /** Prints the `#elifndef` keyword. */
    "#elifndef"?: boolean;
  }
  /**
   * The input of `b.preprocElse()`: a `preproc_else`.
   *
   * ```text
   * #else [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_specifier ; |…
   * ```
   */
  export interface PreprocElse {
    /** The children, in order. Each is one of `access_specifier`, `alias_declaration`, `concept_definition`, `declaration`, `enumerator`, `field_declaration`, … */
    children?: (
      | Child<
          | "access_specifier"
          | "alias_declaration"
          | "concept_definition"
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "friend_declaration"
          | "function_definition"
          | "linkage_specification"
          | "namespace_alias_definition"
          | "namespace_definition"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "static_assert_declaration"
          | "template_declaration"
          | "template_instantiation"
          | "type_definition"
          | Kind.TypeSpecifier
          | "using_declaration"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.preprocFunctionDef()`: a `preproc_function_def`.
   *
   * ```text
   * #define ‹name› ‹parameters› [‹value›] ‹text›
   * ```
   */
  export interface PreprocFunctionDef {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `preproc_params`. Leave it out for an empty `preproc_params`. */
    parameters?: Child<"preproc_params">;
    /** `preproc_arg` */
    value?: Child<"preproc_arg"> | Leaf | string;
  }
  /**
   * The input of `b.preprocIf()`: a `preproc_if`.
   *
   * ```text
   * #if ‹condition› [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_spe…
   * ```
   */
  export interface PreprocIf {
    /** One of `preproc_elif`, `preproc_elifdef`, `preproc_else` */
    alternative?: Child<"preproc_elif" | "preproc_elifdef" | "preproc_else">;
    /** One of `binary_expression`, `call_expression`, `char_literal`, `identifier`, `number_literal`, `parenthesized_expression`, … */
    condition:
      | Child<
          | "binary_expression"
          | "call_expression"
          | "char_literal"
          | "identifier"
          | "number_literal"
          | "parenthesized_expression"
          | "comma_expression"
          | "compound_statement"
          | Kind.Expression
          | "preproc_defined"
          | "unary_expression"
        >
      | Leaf
      | string;
    /** The children, in order. Each is one of `access_specifier`, `alias_declaration`, `concept_definition`, `declaration`, `enumerator`, `field_declaration`, … */
    children?: (
      | Child<
          | "access_specifier"
          | "alias_declaration"
          | "concept_definition"
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "friend_declaration"
          | "function_definition"
          | "linkage_specification"
          | "namespace_alias_definition"
          | "namespace_definition"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "static_assert_declaration"
          | "template_declaration"
          | "template_instantiation"
          | "type_definition"
          | Kind.TypeSpecifier
          | "using_declaration"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.preprocIfdef()`: a `preproc_ifdef`.
   *
   * ```text
   * (#ifdef | #ifndef) ‹name› [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition …
   * ```
   */
  export interface PreprocIfdef {
    /** One of `preproc_elif`, `preproc_elifdef`, `preproc_else` */
    alternative?: Child<"preproc_elif" | "preproc_elifdef" | "preproc_else">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is one of `access_specifier`, `alias_declaration`, `concept_definition`, `declaration`, `enumerator`, `field_declaration`, … */
    children?: (
      | Child<
          | "access_specifier"
          | "alias_declaration"
          | "concept_definition"
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "friend_declaration"
          | "function_definition"
          | "linkage_specification"
          | "namespace_alias_definition"
          | "namespace_definition"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "static_assert_declaration"
          | "template_declaration"
          | "template_instantiation"
          | "type_definition"
          | Kind.TypeSpecifier
          | "using_declaration"
        >
      | Leaf
      | string
    )[];
    /** Prints the `#ifdef` keyword. */
    "#ifdef"?: boolean;
    /** Prints the `#ifndef` keyword. */
    "#ifndef"?: boolean;
  }
  /**
   * The input of `b.preprocInclude()`: a `preproc_include`.
   *
   * ```text
   * #include ‹path› ‹text›
   * ```
   */
  export interface PreprocInclude {
    /** One of `call_expression`, `identifier`, `string_literal`, `system_lib_string` */
    path:
      | Child<"call_expression" | "identifier" | "string_literal" | "system_lib_string">
      | Leaf
      | string;
  }
  /**
   * The input of `b.preprocParams()`: a `preproc_params`.
   *
   * ```text
   * ( [(identifier | ...) [, (identifier | ...)…]] )
   * ```
   */
  export interface PreprocParams {
    /** The children, in order. Each is `identifier` */
    children?: (Child<"identifier"> | Leaf | string)[];
    /** Prints the `...` keyword. */
    "..."?: boolean;
  }
  /**
   * The input of `b.qualifiedIdentifier()`: a `qualified_identifier`.
   *
   * ```text
   * [‹scope›] :: ‹name›
   * ```
   */
  export interface QualifiedIdentifier {
    /** One of `dependent_name`, `destructor_name`, `field_identifier`, `identifier`, `operator_cast`, `operator_name`, …, or `template` */
    name: Many<
      | Child<
          | "dependent_name"
          | "destructor_name"
          | "field_identifier"
          | "identifier"
          | "operator_cast"
          | "operator_name"
          | "pointer_type_declarator"
          | "qualified_identifier"
          | "template_function"
          | "template_method"
          | "template_type"
          | "type_identifier"
        >
      | Leaf
      | string
      | "template"
    >;
    /** One of `decltype`, `dependent_name`, `namespace_identifier`, `template_type` */
    scope?:
      | Child<"decltype" | "dependent_name" | "namespace_identifier" | "template_type">
      | Leaf
      | string;
  }
  /**
   * The input of `b.rawStringLiteral()`: a `raw_string_literal`.
   *
   * ```text
   * (R" | LR" | uR" | UR" | u8R") (‹delimiter› ( ) | ( )) "
   * ```
   */
  export interface RawStringLiteral {
    /** `raw_string_delimiter` */
    delimiter?: Child<"raw_string_delimiter"> | Leaf | string;
    /** The children, in order. Each is one of `raw_string_content`, `raw_string_delimiter` */
    children: (Child<"raw_string_content" | "raw_string_delimiter"> | Leaf | string)[];
    /** Prints the `LR"` keyword. */
    'LR"'?: boolean;
    /** Prints the `R"` keyword. */
    'R"'?: boolean;
    /** Prints the `UR"` keyword. */
    'UR"'?: boolean;
    /** Prints the `u8R"` keyword. */
    'u8R"'?: boolean;
    /** Prints the `uR"` keyword. */
    'uR"'?: boolean;
  }
  /**
   * The input of `b.referenceDeclarator()`: a `reference_declarator`.
   *
   * ```text
   * (& | &&)
   * ```
   */
  export interface ReferenceDeclarator {
    /** The children, in order. Each is one of `_declarator`, `_field_declarator`, `_type_declarator`, `variadic_declarator` */
    children: (
      | Child<Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator | "variadic_declarator">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.requirementSeq()`: a `requirement_seq`.
   *
   * ```text
   * { [(simple_requirement | type_requirement | compound_requirement)…] }
   * ```
   */
  export interface RequirementSeq {
    /** The children, in order. Each is one of `compound_requirement`, `simple_requirement`, `type_requirement` */
    children?: Child<"compound_requirement" | "simple_requirement" | "type_requirement">[];
  }
  /**
   * The input of `b.requiresClause()`: a `requires_clause`.
   *
   * ```text
   * requires ‹constraint›
   * ```
   */
  export interface RequiresClause {
    /** One of `constraint_conjunction`, `constraint_disjunction`, `expression`, `template_type`, `type_identifier`, or `(`, `)` */
    constraint: Many<
      | Child<
          | "constraint_conjunction"
          | "constraint_disjunction"
          | Kind.Expression
          | "template_type"
          | "type_identifier"
        >
      | Leaf
      | string
      | "("
      | ")"
    >;
  }
  /**
   * The input of `b.requiresExpression()`: a `requires_expression`.
   *
   * ```text
   * requires [‹parameters›] ‹requirements›
   * ```
   */
  export interface RequiresExpression {
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** `requirement_seq`. Leave it out for an empty `requirement_seq`. */
    requirements?: Child<"requirement_seq">;
  }
  /**
   * The input of `b.returnStatement()`: a `return_statement`.
   *
   * ```text
   * (return [expression | comma_expression] ; | return initializer_list ;)
   * ```
   */
  export interface ReturnStatement {
    /** The children, in order. Each is one of `comma_expression`, `expression`, `initializer_list` */
    children?: (Child<"comma_expression" | Kind.Expression | "initializer_list"> | Leaf | string)[];
    /** Prints the `return` keyword. */
    return?: boolean;
  }
  /**
   * The input of `b.sehExceptClause()`: a `seh_except_clause`.
   *
   * ```text
   * __except ‹filter› ‹body›
   * ```
   */
  export interface SehExceptClause {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** One of `parenthesized_expression`, `comma_expression`, `compound_statement`, `expression`, `preproc_defined` */
    filter:
      | Child<
          | "parenthesized_expression"
          | "comma_expression"
          | "compound_statement"
          | Kind.Expression
          | "preproc_defined"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.sehFinallyClause()`: a `seh_finally_clause`.
   *
   * ```text
   * __finally ‹body›
   * ```
   */
  export interface SehFinallyClause {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
  }
  /**
   * The input of `b.sehTryStatement()`: a `seh_try_statement`.
   *
   * ```text
   * __try ‹body› (seh_except_clause | seh_finally_clause)
   * ```
   */
  export interface SehTryStatement {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** The children, in order. Each is one of `seh_except_clause`, `seh_finally_clause` */
    children: Child<"seh_except_clause" | "seh_finally_clause">[];
  }
  /**
   * The input of `b.simpleRequirement()`: a `simple_requirement`.
   *
   * ```text
   * expression_statement
   * ```
   */
  export interface SimpleRequirement {
    /** The children, in order. Each is one of `comma_expression`, `expression` */
    children?: (Child<"comma_expression" | Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.sizedTypeSpecifier()`: a `sized_type_specifier`.
   *
   * ```text
   * ([(signed | unsigned | long | short)…] [‹type›] (signed | unsigned | long | short)… | (signed | unsigned | long | short)… [type_qualifier…]…
   * ```
   */
  export interface SizedTypeSpecifier {
    /** One of `primitive_type`, `type_identifier` */
    type?: Child<"primitive_type" | "type_identifier"> | Leaf | string;
    /** The children, in order. Each is `type_qualifier` */
    children?: Child<"type_qualifier">[];
    /** Prints the `long` keyword. */
    long?: boolean;
    /** Prints the `short` keyword. */
    short?: boolean;
    /** Prints the `signed` keyword. */
    signed?: boolean;
    /** Prints the `unsigned` keyword. */
    unsigned?: boolean;
  }
  /**
   * The input of `b.sizeofExpression()`: a `sizeof_expression`.
   *
   * ```text
   * (sizeof (‹value› | ( ‹type› )) | sizeof ... ( ‹value› ))
   * ```
   */
  export interface SizeofExpression {
    /** `type_descriptor` */
    type?: Child<"type_descriptor">;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** Prints the `...` keyword. */
    "..."?: boolean;
    /** Prints the `sizeof` keyword. */
    sizeof?: boolean;
  }
  /**
   * The input of `b.staticAssertDeclaration()`: a `static_assert_declaration`.
   *
   * ```text
   * static_assert ( ‹condition› [, ‹message›] ) ;
   * ```
   */
  export interface StaticAssertDeclaration {
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
    /** One of `concatenated_string`, `raw_string_literal`, `string_literal` */
    message?: Child<"concatenated_string" | "raw_string_literal" | "string_literal">;
  }
  /**
   * The input of `b.stringLiteral()`: a `string_literal`.
   *
   * ```text
   * (L" | u" | U" | u8" | ") [(string_content | escape_sequence)…] "
   * ```
   */
  export interface StringLiteral {
    /** The children, in order. Each is one of `escape_sequence`, `string_content` */
    children?: (Child<"escape_sequence" | "string_content"> | Leaf | string)[];
    /** Prints the `L"` keyword. */
    'L"'?: boolean;
    /** Prints the `U"` keyword. */
    'U"'?: boolean;
    /** Prints the `u"` keyword. */
    'u"'?: boolean;
    /** Prints the `u8"` keyword. */
    'u8"'?: boolean;
  }
  /**
   * The input of `b.structSpecifier()`: a `struct_specifier`.
   *
   * ```text
   * struct [(attribute_specifier | alignas_qualifier)…] [ms_declspec_modifier] [attribute_declaration…] (‹name› | [‹name›] [virtual_specifier] …
   * ```
   */
  export interface StructSpecifier {
    /** `field_declaration_list`. Leave it out for an empty `field_declaration_list`. */
    body?: Child<"field_declaration_list">;
    /** One of `qualified_identifier`, `template_type`, `type_identifier` */
    name?: Child<"qualified_identifier" | "template_type" | "type_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `alignas_qualifier`, `attribute_declaration`, `attribute_specifier`, `base_class_clause`, `ms_declspec_modifier`, `virtual_specifier` */
    children?: (
      | Child<
          | "alignas_qualifier"
          | "attribute_declaration"
          | "attribute_specifier"
          | "base_class_clause"
          | "ms_declspec_modifier"
          | "virtual_specifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.structuredBindingDeclarator()`: a `structured_binding_declarator`.
   *
   * ```text
   * [ identifier [, identifier…] ]
   * ```
   */
  export interface StructuredBindingDeclarator {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.subscriptArgumentList()`: a `subscript_argument_list`.
   *
   * ```text
   * [ [(expression | initializer_list) [, (expression | initializer_list)…]] ]
   * ```
   */
  export interface SubscriptArgumentList {
    /** The children, in order. Each is one of `expression`, `initializer_list` */
    children?: (Child<Kind.Expression | "initializer_list"> | Leaf | string)[];
  }
  /**
   * The input of `b.subscriptDesignator()`: a `subscript_designator`.
   *
   * ```text
   * [ expression ]
   * ```
   */
  export interface SubscriptDesignator {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.subscriptExpression()`: a `subscript_expression`.
   *
   * ```text
   * ‹argument› ‹indices›
   * ```
   */
  export interface SubscriptExpression {
    /** `expression` */
    argument: Child<Kind.Expression> | Leaf | string;
    /** `subscript_argument_list`. Leave it out for an empty `subscript_argument_list`. */
    indices?: Child<"subscript_argument_list">;
  }
  /**
   * The input of `b.subscriptRangeDesignator()`: a `subscript_range_designator`.
   *
   * ```text
   * [ ‹start› ... ‹end› ]
   * ```
   */
  export interface SubscriptRangeDesignator {
    /** `expression` */
    end: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    start: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.switchStatement()`: a `switch_statement`.
   *
   * ```text
   * switch ‹condition› ‹body›
   * ```
   */
  export interface SwitchStatement {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** `condition_clause` */
    condition: Child<"condition_clause">;
  }
  /**
   * The input of `b.templateArgumentList()`: a `template_argument_list`.
   *
   * ```text
   * < [(type_descriptor | parameter_pack_expansion | expression) [, (type_descriptor | parameter_pack_expansion | expression)…]] >
   * ```
   */
  export interface TemplateArgumentList {
    /** The children, in order. Each is one of `expression`, `type_descriptor` */
    children?: (Child<Kind.Expression | "type_descriptor"> | Leaf | string)[];
  }
  /**
   * The input of `b.templateDeclaration()`: a `template_declaration`.
   *
   * ```text
   * template ‹parameters› [requires_clause] (type_specifier ; | alias_declaration | declaration | template_declaration | function_definition | …
   * ```
   */
  export interface TemplateDeclaration {
    /** `template_parameter_list`. Leave it out for an empty `template_parameter_list`. */
    parameters?: Child<"template_parameter_list">;
    /** The children, in order. Each is one of `alias_declaration`, `concept_definition`, `declaration`, `friend_declaration`, `function_definition`, `requires_clause`, … */
    children: (
      | Child<
          | "alias_declaration"
          | "concept_definition"
          | "declaration"
          | "friend_declaration"
          | "function_definition"
          | "requires_clause"
          | "template_declaration"
          | Kind.TypeSpecifier
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.templateFunction()`: a `template_function`.
   *
   * ```text
   * ‹name› ‹arguments›
   * ```
   */
  export interface TemplateFunction {
    /** `template_argument_list`. Leave it out for an empty `template_argument_list`. */
    arguments?: Child<"template_argument_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
  }
  /**
   * The input of `b.templateInstantiation()`: a `template_instantiation`.
   *
   * ```text
   * template [[((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹t…
   * ```
   */
  export interface TemplateInstantiation {
    /** `_declarator` */
    declarator: Child<Kind.Declarator> | Leaf | string;
    /** `type_specifier` */
    type?: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `ms_declspec_modifier`, `storage_class_specifier`, `type_qualifier` */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "ms_declspec_modifier"
          | "storage_class_specifier"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.templateMethod()`: a `template_method`.
   *
   * ```text
   * ‹name› ‹arguments›
   * ```
   */
  export interface TemplateMethod {
    /** `template_argument_list`. Leave it out for an empty `template_argument_list`. */
    arguments?: Child<"template_argument_list">;
    /** One of `field_identifier`, `operator_name` */
    name: Child<"field_identifier" | "operator_name"> | Leaf | string;
  }
  /**
   * The input of `b.templateParameterList()`: a `template_parameter_list`.
   *
   * ```text
   * < [(parameter_declaration | optional_parameter_declaration | type_parameter_declaration | variadic_parameter_declaration | variadic_type_pa…
   * ```
   */
  export interface TemplateParameterList {
    /** The children, in order. Each is one of `optional_parameter_declaration`, `optional_type_parameter_declaration`, `parameter_declaration`, `template_template_parameter_declaration`, `type_parameter_declaration`, `variadic_parameter_declaration`, … */
    children?: Child<
      | "optional_parameter_declaration"
      | "optional_type_parameter_declaration"
      | "parameter_declaration"
      | "template_template_parameter_declaration"
      | "type_parameter_declaration"
      | "variadic_parameter_declaration"
      | "variadic_type_parameter_declaration"
    >[];
  }
  /**
   * The input of `b.templateTemplateParameterDeclaration()`: a `template_template_parameter_declaration`.
   *
   * ```text
   * template ‹parameters› (type_parameter_declaration | variadic_type_parameter_declaration | optional_type_parameter_declaration)
   * ```
   */
  export interface TemplateTemplateParameterDeclaration {
    /** `template_parameter_list`. Leave it out for an empty `template_parameter_list`. */
    parameters?: Child<"template_parameter_list">;
    /** The children, in order. Each is one of `optional_type_parameter_declaration`, `type_parameter_declaration`, `variadic_type_parameter_declaration` */
    children: Child<
      | "optional_type_parameter_declaration"
      | "type_parameter_declaration"
      | "variadic_type_parameter_declaration"
    >[];
  }
  /**
   * The input of `b.templateType()`: a `template_type`.
   *
   * ```text
   * ‹name› ‹arguments›
   * ```
   */
  export interface TemplateType {
    /** `template_argument_list`. Leave it out for an empty `template_argument_list`. */
    arguments?: Child<"template_argument_list">;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.throwSpecifier()`: a `throw_specifier`.
   *
   * ```text
   * throw ( [type_descriptor [, type_descriptor…]] )
   * ```
   */
  export interface ThrowSpecifier {
    /** The children, in order. Each is `type_descriptor` */
    children?: Child<"type_descriptor">[];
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
   * The input of `b.trailingReturnType()`: a `trailing_return_type`.
   *
   * ```text
   * -> type_descriptor
   * ```
   */
  export interface TrailingReturnType {
    /** The children, in order. Each is `type_descriptor` */
    children: Child<"type_descriptor">[];
  }
  /**
   * The input of `b.translationUnit()`: a `translation_unit`.
   *
   * ```text
   * [(function_definition | linkage_specification | declaration | ((case_statement | attributed_statement | labeled_statement | compound_statem…
   * ```
   */
  export interface TranslationUnit {
    /** The children, in order. Each is one of `alias_declaration`, `attributed_statement`, `break_statement`, `case_statement`, `co_return_statement`, `co_yield_statement`, … */
    children?: (
      | Child<
          | "alias_declaration"
          | "attributed_statement"
          | "break_statement"
          | "case_statement"
          | "co_return_statement"
          | "co_yield_statement"
          | "compound_statement"
          | "concept_definition"
          | "continue_statement"
          | "declaration"
          | "do_statement"
          | "expression_statement"
          | "for_range_loop"
          | "for_statement"
          | "function_definition"
          | "goto_statement"
          | "if_statement"
          | "labeled_statement"
          | "linkage_specification"
          | "namespace_alias_definition"
          | "namespace_definition"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | "return_statement"
          | "static_assert_declaration"
          | "switch_statement"
          | "template_declaration"
          | "template_instantiation"
          | "throw_statement"
          | "try_statement"
          | "type_definition"
          | Kind.TypeSpecifier
          | "using_declaration"
          | "while_statement"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.tryStatement()`: a `try_statement`.
   *
   * ```text
   * try ‹body› catch_clause…
   * ```
   */
  export interface TryStatement {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** The children, in order. Each is one of `catch_clause`, `field_initializer_list` */
    children: Child<"catch_clause" | "field_initializer_list">[];
  }
  /**
   * The input of `b.typeDefinition()`: a `type_definition`.
   *
   * ```text
   * [__extension__] typedef [type_qualifier…] ‹type› [type_qualifier…] ‹declarator› [, ‹declarator›…] [attribute_specifier…] ;
   * ```
   */
  export interface TypeDefinition {
    /** `_type_declarator` */
    declarator: Many<Child<Kind.TypeDeclarator> | Leaf | string>;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_specifier`, `type_qualifier` */
    children?: Child<"attribute_specifier" | "type_qualifier">[];
    /** Prints the `__extension__` keyword. */
    __extension__?: boolean;
  }
  /**
   * The input of `b.typeDescriptor()`: a `type_descriptor`.
   *
   * ```text
   * [type_qualifier…] ‹type› [type_qualifier…] [‹declarator›]
   * ```
   */
  export interface TypeDescriptor {
    /** `_abstract_declarator` */
    declarator?: Child<Kind.AbstractDeclarator>;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is `type_qualifier` */
    children?: Child<"type_qualifier">[];
  }
  /**
   * The input of `b.typeParameterDeclaration()`: a `type_parameter_declaration`.
   *
   * ```text
   * (typename | class) [type_identifier]
   * ```
   */
  export interface TypeParameterDeclaration {
    /** The children, in order. Each is `type_identifier` */
    children?: (Child<"type_identifier"> | Leaf | string)[];
    /** Prints the `class` keyword. */
    class?: boolean;
    /** Prints the `typename` keyword. */
    typename?: boolean;
  }
  /**
   * The input of `b.typeQualifier()`: a `type_qualifier`.
   *
   * ```text
   * ((const | constexpr | volatile | restrict | __restrict__ | __extension__ | _Atomic | _Noreturn | noreturn | _Nonnull | alignas_qualifier) |…
   * ```
   */
  export interface TypeQualifier {
    /** The children, in order. Each is `alignas_qualifier` */
    children?: Child<"alignas_qualifier">[];
    /** Prints the `_Atomic` keyword. */
    _Atomic?: boolean;
    /** Prints the `_Nonnull` keyword. */
    _Nonnull?: boolean;
    /** Prints the `_Noreturn` keyword. */
    _Noreturn?: boolean;
    /** Prints the `__extension__` keyword. */
    __extension__?: boolean;
    /** Prints the `__restrict__` keyword. */
    __restrict__?: boolean;
    /** Prints the `const` keyword. */
    const?: boolean;
    /** Prints the `consteval` keyword. */
    consteval?: boolean;
    /** Prints the `constexpr` keyword. */
    constexpr?: boolean;
    /** Prints the `constinit` keyword. */
    constinit?: boolean;
    /** Prints the `mutable` keyword. */
    mutable?: boolean;
    /** Prints the `noreturn` keyword. */
    noreturn?: boolean;
    /** Prints the `restrict` keyword. */
    restrict?: boolean;
    /** Prints the `volatile` keyword. */
    volatile?: boolean;
  }
  /**
   * The input of `b.typeRequirement()`: a `type_requirement`.
   *
   * ```text
   * typename (type_identifier | template_type | qualified_identifier)
   * ```
   */
  export interface TypeRequirement {
    /** The children, in order. Each is one of `qualified_identifier`, `template_type`, `type_identifier` */
    children: (
      | Child<"qualified_identifier" | "template_type" | "type_identifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.unaryExpression()`: a `unary_expression`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   */
  export interface UnaryExpression {
    /** One of `expression`, `preproc_defined` */
    argument: Child<Kind.Expression | "preproc_defined"> | Leaf | string;
    /** `!`, `+`, `-`, `compl`, `not`, `~` */
    operator: "!" | "+" | "-" | "compl" | "not" | "~";
  }
  /**
   * The input of `b.unionSpecifier()`: a `union_specifier`.
   *
   * ```text
   * union [(attribute_specifier | alignas_qualifier)…] [ms_declspec_modifier] [attribute_declaration…] (‹name› | [‹name›] [virtual_specifier] […
   * ```
   */
  export interface UnionSpecifier {
    /** `field_declaration_list`. Leave it out for an empty `field_declaration_list`. */
    body?: Child<"field_declaration_list">;
    /** One of `qualified_identifier`, `template_type`, `type_identifier` */
    name?: Child<"qualified_identifier" | "template_type" | "type_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `alignas_qualifier`, `attribute_declaration`, `attribute_specifier`, `base_class_clause`, `ms_declspec_modifier`, `virtual_specifier` */
    children?: (
      | Child<
          | "alignas_qualifier"
          | "attribute_declaration"
          | "attribute_specifier"
          | "base_class_clause"
          | "ms_declspec_modifier"
          | "virtual_specifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.updateExpression()`: a `update_expression`.
   *
   * ```text
   * (‹operator› ‹argument› | ‹argument› ‹operator›)
   * ```
   */
  export interface UpdateExpression {
    /** `expression` */
    argument: Child<Kind.Expression> | Leaf | string;
    /** `++`, `--` */
    operator: "++" | "--";
  }
  /**
   * The input of `b.userDefinedLiteral()`: a `user_defined_literal`.
   *
   * ```text
   * (number_literal | char_literal | (string_literal | raw_string_literal | concatenated_string)) literal_suffix
   * ```
   */
  export interface UserDefinedLiteral {
    /** The children, in order. Each is one of `char_literal`, `concatenated_string`, `literal_suffix`, `number_literal`, `raw_string_literal`, `string_literal` */
    children: (
      | Child<
          | "char_literal"
          | "concatenated_string"
          | "literal_suffix"
          | "number_literal"
          | "raw_string_literal"
          | "string_literal"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.usingDeclaration()`: a `using_declaration`.
   *
   * ```text
   * using [namespace | enum] (identifier | qualified_identifier) ;
   * ```
   */
  export interface UsingDeclaration {
    /** The children, in order. Each is one of `identifier`, `qualified_identifier` */
    children: (Child<"identifier" | "qualified_identifier"> | Leaf | string)[];
    /** Prints the `enum` keyword. */
    enum?: boolean;
    /** Prints the `namespace` keyword. */
    namespace?: boolean;
  }
  /**
   * The input of `b.variadicDeclarator()`: a `variadic_declarator`.
   *
   * ```text
   * ... [identifier]
   * ```
   */
  export interface VariadicDeclarator {
    /** The children, in order. Each is `identifier` */
    children?: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.variadicParameterDeclaration()`: a `variadic_parameter_declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   */
  export interface VariadicParameterDeclaration {
    /** One of `reference_declarator`, `variadic_declarator` */
    declarator: Child<"reference_declarator" | "variadic_declarator">;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `ms_declspec_modifier`, `storage_class_specifier`, `type_qualifier` */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "ms_declspec_modifier"
          | "storage_class_specifier"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `virtual` keyword. */
    virtual?: boolean;
  }
  /**
   * The input of `b.variadicTypeParameterDeclaration()`: a `variadic_type_parameter_declaration`.
   *
   * ```text
   * (typename | class) ... [type_identifier]
   * ```
   */
  export interface VariadicTypeParameterDeclaration {
    /** The children, in order. Each is `type_identifier` */
    children?: (Child<"type_identifier"> | Leaf | string)[];
    /** Prints the `class` keyword. */
    class?: boolean;
    /** Prints the `typename` keyword. */
    typename?: boolean;
  }
  /**
   * The input of `b.whileStatement()`: a `while_statement`.
   *
   * ```text
   * while ‹condition› ‹body›
   * ```
   */
  export interface WhileStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `condition_clause` */
    condition: Child<"condition_clause">;
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `abstract_array_declarator`.
   *
   * ```text
   * [‹declarator›] [ [(type_qualifier | static)…] [‹size›] ]
   * ```
   *
   * Optional: `declarator`, `size`, `children`.
   * Keywords: `static`.
   */
  abstractArrayDeclarator(
    input?: Input.AbstractArrayDeclarator | Child<"type_qualifier">[],
  ): Built<"abstract_array_declarator">;
  /**
   * Builds a `abstract_function_declarator`.
   *
   * ```text
   * [‹declarator›] ‹parameters› [attribute_specifier… [type_qualifier…] | [attribute_specifier…] type_qualifier…] [ref_qualifier] [noexcept | t…
   * ```
   *
   * Optional: `declarator`, `parameters`, `children`.
   */
  abstractFunctionDeclarator(
    input?:
      | Input.AbstractFunctionDeclarator
      | (
          | Child<
              | "attribute_declaration"
              | "attribute_specifier"
              | "gnu_asm_expression"
              | "noexcept"
              | "ref_qualifier"
              | "requires_clause"
              | "throw_specifier"
              | "trailing_return_type"
              | "type_qualifier"
              | "virtual_specifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"abstract_function_declarator">;
  /**
   * Builds a `abstract_parenthesized_declarator`.
   *
   * ```text
   * ( [ms_call_modifier] )
   * ```
   *
   * Required: `children`.
   */
  abstractParenthesizedDeclarator(
    input:
      | Input.AbstractParenthesizedDeclarator
      | (Child<Kind.AbstractDeclarator | "ms_call_modifier"> | Leaf | string)[],
  ): Built<"abstract_parenthesized_declarator">;
  /**
   * Builds a `abstract_pointer_declarator`.
   *
   * ```text
   * * [ms_pointer_modifier…] [type_qualifier…] [‹declarator›]
   * ```
   *
   * Optional: `declarator`, `children`.
   */
  abstractPointerDeclarator(
    input?: Input.AbstractPointerDeclarator | Child<"ms_pointer_modifier" | "type_qualifier">[],
  ): Built<"abstract_pointer_declarator">;
  /**
   * Builds a `abstract_reference_declarator`.
   *
   * ```text
   * (& | &&)
   * ```
   *
   * Optional: `children`.
   */
  abstractReferenceDeclarator(
    input?: Input.AbstractReferenceDeclarator | Child<Kind.AbstractDeclarator>[],
  ): Built<"abstract_reference_declarator">;
  /**
   * A `access_specifier`, from its text.
   *
   * ```text
   * (public | private | protected)
   * ```
   */
  accessSpecifier(text?: string): Built<"access_specifier">;
  /**
   * Builds a `alias_declaration`.
   *
   * ```text
   * using ‹name› [attribute_declaration…] = ‹type› ;
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `children`.
   */
  aliasDeclaration(input: Input.AliasDeclaration): Built<"alias_declaration">;
  /**
   * Builds a `alignas_qualifier`.
   *
   * ```text
   * (alignas | _Alignas) ( (expression | type_descriptor) )
   * ```
   *
   * Required: `children`.
   * Keywords: `_Alignas`, `alignas`.
   */
  alignasQualifier(
    input: Input.AlignasQualifier | (Child<Kind.Expression | "type_descriptor"> | Leaf | string)[],
  ): Built<"alignas_qualifier">;
  /**
   * Builds a `alignof_expression`.
   *
   * ```text
   * (__alignof__ | __alignof | _alignof | alignof | _Alignof) ( ‹type› )
   * ```
   *
   * Required: `type`.
   * Keywords: `_Alignof`, `__alignof`, `__alignof__`, `_alignof`, `alignof`.
   */
  alignofExpression(input: Input.AlignofExpression): Built<"alignof_expression">;
  /**
   * Builds a `argument_list`.
   *
   * ```text
   * ( [(expression | initializer_list | compound_statement) [, (expression | initializer_list | compound_statement)…]] )
   * ```
   *
   * Optional: `children`.
   */
  argumentList(
    input?:
      | Input.ArgumentList
      | (
          | Child<"compound_statement" | Kind.Expression | "initializer_list" | "preproc_defined">
          | Leaf
          | string
        )[],
  ): Built<"argument_list">;
  /**
   * Builds a `array_declarator`.
   *
   * ```text
   * ‹declarator› [ [(type_qualifier | static)…] [‹size›] ]
   * ```
   *
   * Required: `declarator`.
   * Optional: `size`, `children`.
   * Keywords: `static`.
   */
  arrayDeclarator(input: Input.ArrayDeclarator): Built<"array_declarator">;
  /**
   * Builds a `assignment_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`.
   * Optional: `right`.
   */
  assignmentExpression(input: Input.AssignmentExpression): Built<"assignment_expression">;
  /**
   * Builds a `attribute`.
   *
   * ```text
   * [‹prefix› ::] ‹name› [argument_list]
   * ```
   *
   * Required: `name`.
   * Optional: `prefix`, `children`.
   */
  attribute(input: Input.Attribute): Built<"attribute">;
  /**
   * Builds a `attribute_declaration`.
   *
   * ```text
   * [[ attribute [, attribute…] ]]
   * ```
   *
   * Required: `children`.
   */
  attributeDeclaration(
    input: Input.AttributeDeclaration | Child<"attribute">[],
  ): Built<"attribute_declaration">;
  /**
   * Builds a `attribute_specifier`.
   *
   * ```text
   * (__attribute__ | __attribute) ( argument_list )
   * ```
   *
   * Optional: `children`.
   * Keywords: `__attribute`, `__attribute__`.
   */
  attributeSpecifier(
    input?: Input.AttributeSpecifier | Child<"argument_list">[],
  ): Built<"attribute_specifier">;
  /**
   * Builds a `attributed_declarator`.
   *
   * ```text
   * attribute_declaration…
   * ```
   *
   * Required: `children`.
   */
  attributedDeclarator(
    input:
      | Input.AttributedDeclarator
      | (
          | Child<
              Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator | "attribute_declaration"
            >
          | Leaf
          | string
        )[],
  ): Built<"attributed_declarator">;
  /**
   * Builds a `attributed_statement`.
   *
   * ```text
   * attribute_declaration… statement
   * ```
   *
   * Required: `children`.
   */
  attributedStatement(
    input:
      | Input.AttributedStatement
      | (Child<"attribute_declaration" | Kind.Statement> | Leaf | string)[],
  ): Built<"attributed_statement">;
  /**
   * Builds a `base_class_clause`.
   *
   * ```text
   * : [attribute_declaration…] [access_specifier | access_specifier [virtual] | virtual [access_specifier]] (type_identifier | template_type | …
   * ```
   *
   * Required: `children`.
   * Keywords: `...`, `virtual`.
   */
  baseClassClause(
    input:
      | Input.BaseClassClause
      | (
          | Child<
              | "access_specifier"
              | "attribute_declaration"
              | "qualified_identifier"
              | "template_type"
              | "type_identifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"base_class_clause">;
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
   * Builds a `bitfield_clause`.
   *
   * ```text
   * : expression
   * ```
   *
   * Required: `children`.
   */
  bitfieldClause(
    input: Input.BitfieldClause | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"bitfield_clause">;
  /**
   * A `break_statement`, from its text.
   *
   * ```text
   * break ;
   * ```
   */
  breakStatement(text?: string): Built<"break_statement">;
  /**
   * Builds a `call_expression`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   *
   * Required: `function`.
   * Optional: `arguments`.
   */
  callExpression(input: Input.CallExpression): Built<"call_expression">;
  /**
   * Builds a `case_statement`.
   *
   * ```text
   * (case ‹value› | default) : [(((attributed_statement | labeled_statement | compound_statement | expression_statement | if_statement | switch…
   * ```
   *
   * Optional: `value`, `children`.
   * Keywords: `default`.
   */
  caseStatement(
    input?:
      | Input.CaseStatement
      | (
          | Child<
              | "attributed_statement"
              | "break_statement"
              | "co_return_statement"
              | "co_yield_statement"
              | "compound_statement"
              | "continue_statement"
              | "declaration"
              | "do_statement"
              | "expression_statement"
              | "for_range_loop"
              | "for_statement"
              | "goto_statement"
              | "if_statement"
              | "labeled_statement"
              | "return_statement"
              | "seh_leave_statement"
              | "seh_try_statement"
              | "switch_statement"
              | "throw_statement"
              | "try_statement"
              | "type_definition"
              | "while_statement"
            >
          | Leaf
          | string
        )[],
  ): Built<"case_statement">;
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
   * catch ‹parameters› ‹body›
   * ```
   *
   * Optional: `body`, `parameters`.
   */
  catchClause(input?: Input.CatchClause): Built<"catch_clause">;
  /**
   * Builds a `char_literal`.
   *
   * ```text
   * (L' | u' | U' | u8' | ') (escape_sequence | character)… '
   * ```
   *
   * Required: `children`.
   * Keywords: `L'`, `U'`, `u'`, `u8'`.
   */
  charLiteral(
    input: Input.CharLiteral | (Child<"character" | "escape_sequence"> | Leaf | string)[],
  ): Built<"char_literal">;
  /**
   * Builds a `class_specifier`.
   *
   * ```text
   * class [(attribute_specifier | alignas_qualifier)…] [ms_declspec_modifier] [attribute_declaration…] (‹name› | [‹name›] [virtual_specifier] […
   * ```
   *
   * Optional: `body`, `name`, `children`.
   */
  classSpecifier(
    input?:
      | Input.ClassSpecifier
      | (
          | Child<
              | "alignas_qualifier"
              | "attribute_declaration"
              | "attribute_specifier"
              | "base_class_clause"
              | "ms_declspec_modifier"
              | "virtual_specifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"class_specifier">;
  /**
   * Builds a `co_await_expression`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   *
   * Required: `argument`, `operator`.
   */
  coAwaitExpression(input: Input.CoAwaitExpression): Built<"co_await_expression">;
  /**
   * Builds a `co_return_statement`.
   *
   * ```text
   * co_return [expression] ;
   * ```
   *
   * Optional: `children`.
   */
  coReturnStatement(
    input?: Input.CoReturnStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"co_return_statement">;
  /**
   * Builds a `co_yield_statement`.
   *
   * ```text
   * co_yield expression ;
   * ```
   *
   * Required: `children`.
   */
  coYieldStatement(
    input: Input.CoYieldStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"co_yield_statement">;
  /**
   * Builds a `comma_expression`.
   *
   * ```text
   * ‹left› , ‹right›
   * ```
   *
   * Required: `left`, `right`.
   */
  commaExpression(input: Input.CommaExpression): Built<"comma_expression">;
  /**
   * Builds a `compound_literal_expression`.
   *
   * ```text
   * (( ‹type› ) ‹value› | ‹type› ‹value›)
   * ```
   *
   * Required: `type`.
   * Optional: `value`.
   */
  compoundLiteralExpression(
    input: Input.CompoundLiteralExpression,
  ): Built<"compound_literal_expression">;
  /**
   * Builds a `compound_requirement`.
   *
   * ```text
   * { expression } [noexcept] [trailing_return_type] ;
   * ```
   *
   * Required: `children`.
   * Keywords: `noexcept`.
   */
  compoundRequirement(
    input:
      | Input.CompoundRequirement
      | (Child<Kind.Expression | "trailing_return_type"> | Leaf | string)[],
  ): Built<"compound_requirement">;
  /**
   * Builds a `compound_statement`.
   *
   * ```text
   * { [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_specifier ; | pre…
   * ```
   *
   * Optional: `children`.
   */
  compoundStatement(
    input?:
      | Input.CompoundStatement
      | (
          | Child<
              | "alias_declaration"
              | "concept_definition"
              | "declaration"
              | "function_definition"
              | "linkage_specification"
              | "namespace_alias_definition"
              | "namespace_definition"
              | "preproc_call"
              | "preproc_def"
              | "preproc_function_def"
              | "preproc_if"
              | "preproc_ifdef"
              | "preproc_include"
              | Kind.Statement
              | "static_assert_declaration"
              | "template_declaration"
              | "template_instantiation"
              | "type_definition"
              | Kind.TypeSpecifier
              | "using_declaration"
            >
          | Leaf
          | string
        )[],
  ): Built<"compound_statement">;
  /**
   * Builds a `concatenated_string`.
   *
   * ```text
   * (identifier | string_literal | raw_string_literal) (string_literal | raw_string_literal) [(identifier | string_literal | raw_string_literal…
   * ```
   *
   * Required: `children`.
   */
  concatenatedString(
    input:
      | Input.ConcatenatedString
      | (Child<"identifier" | "raw_string_literal" | "string_literal"> | Leaf | string)[],
  ): Built<"concatenated_string">;
  /**
   * Builds a `concept_definition`.
   *
   * ```text
   * concept ‹name› = expression ;
   * ```
   *
   * Required: `name`, `children`.
   */
  conceptDefinition(input: Input.ConceptDefinition): Built<"concept_definition">;
  /**
   * Builds a `condition_clause`.
   *
   * ```text
   * ( [‹initializer›] ‹value› )
   * ```
   *
   * Required: `value`.
   * Optional: `initializer`.
   */
  conditionClause(input: Input.ConditionClause): Built<"condition_clause">;
  /**
   * Builds a `conditional_expression`.
   *
   * ```text
   * ‹condition› ? [‹consequence›] : ‹alternative›
   * ```
   *
   * Required: `alternative`, `condition`.
   * Optional: `consequence`.
   */
  conditionalExpression(input: Input.ConditionalExpression): Built<"conditional_expression">;
  /**
   * Builds a `constraint_conjunction`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  constraintConjunction(input: Input.ConstraintConjunction): Built<"constraint_conjunction">;
  /**
   * Builds a `constraint_disjunction`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  constraintDisjunction(input: Input.ConstraintDisjunction): Built<"constraint_disjunction">;
  /**
   * A `continue_statement`, from its text.
   *
   * ```text
   * continue ;
   * ```
   */
  continueStatement(text?: string): Built<"continue_statement">;
  /**
   * Builds a `declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   *
   * Required: `declarator`.
   * Optional: `defaultValue`, `type`, `value`, `children`.
   * Keywords: `virtual`.
   */
  declaration(input: Input.Declaration): Built<"declaration">;
  /**
   * Builds a `declaration_list`.
   *
   * ```text
   * { [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_specifier ; | pre…
   * ```
   *
   * Optional: `children`.
   */
  declarationList(
    input?:
      | Input.DeclarationList
      | (
          | Child<
              | "alias_declaration"
              | "concept_definition"
              | "declaration"
              | "function_definition"
              | "linkage_specification"
              | "namespace_alias_definition"
              | "namespace_definition"
              | "preproc_call"
              | "preproc_def"
              | "preproc_function_def"
              | "preproc_if"
              | "preproc_ifdef"
              | "preproc_include"
              | Kind.Statement
              | "static_assert_declaration"
              | "template_declaration"
              | "template_instantiation"
              | "type_definition"
              | Kind.TypeSpecifier
              | "using_declaration"
            >
          | Leaf
          | string
        )[],
  ): Built<"declaration_list">;
  /**
   * Builds a `decltype`.
   *
   * ```text
   * decltype ( expression )
   * ```
   *
   * Required: `children`.
   */
  decltype(
    input: Input.Decltype | (Child<"auto" | Kind.Expression> | Leaf | string)[],
  ): Built<"decltype">;
  /**
   * A `default_method_clause`, from its text.
   *
   * ```text
   * = default ;
   * ```
   */
  defaultMethodClause(text?: string): Built<"default_method_clause">;
  /**
   * Builds a `delete_expression`.
   *
   * ```text
   * [::] delete [[ ]] expression
   * ```
   *
   * Required: `children`.
   */
  deleteExpression(
    input: Input.DeleteExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"delete_expression">;
  /**
   * A `delete_method_clause`, from its text.
   *
   * ```text
   * = delete ;
   * ```
   */
  deleteMethodClause(text?: string): Built<"delete_method_clause">;
  /**
   * Builds a `dependent_name`.
   *
   * ```text
   * dependent_field_identifier
   * ```
   *
   * Required: `children`.
   */
  dependentName(
    input: Input.DependentName | Child<"template_function" | "template_method" | "template_type">[],
  ): Built<"dependent_name">;
  /**
   * Builds a `dependent_type`.
   *
   * ```text
   * typename type_specifier
   * ```
   *
   * Required: `children`.
   */
  dependentType(
    input: Input.DependentType | (Child<Kind.TypeSpecifier> | Leaf | string)[],
  ): Built<"dependent_type">;
  /**
   * Builds a `destructor_name`.
   *
   * ```text
   * ~ identifier
   * ```
   *
   * Required: `children`.
   */
  destructorName(
    input: Input.DestructorName | (Child<"identifier"> | Leaf | string)[],
  ): Built<"destructor_name">;
  /**
   * Builds a `do_statement`.
   *
   * ```text
   * do ‹body› while ‹condition› ;
   * ```
   *
   * Required: `body`, `condition`.
   */
  doStatement(input: Input.DoStatement): Built<"do_statement">;
  /**
   * Builds a `else_clause`.
   *
   * ```text
   * else statement
   * ```
   *
   * Required: `children`.
   */
  elseClause(
    input: Input.ElseClause | (Child<Kind.Statement> | Leaf | string)[],
  ): Built<"else_clause">;
  /**
   * Builds a `enum_specifier`.
   *
   * ```text
   * enum [class | struct] (‹name› [: ‹base›] [‹body›] | ‹body›) [attribute_specifier]
   * ```
   *
   * Optional: `base`, `body`, `name`, `children`.
   * Keywords: `class`, `struct`.
   */
  enumSpecifier(
    input?: Input.EnumSpecifier | Child<"attribute_specifier">[],
  ): Built<"enum_specifier">;
  /**
   * Builds a `enumerator`.
   *
   * ```text
   * ‹name› [= ‹value›]
   * ```
   *
   * Required: `name`.
   * Optional: `value`.
   */
  enumerator(input: Input.Enumerator): Built<"enumerator">;
  /**
   * Builds a `enumerator_list`.
   *
   * ```text
   * { [(enumerator , | preproc_if | preproc_ifdef | preproc_call ,)…] [enumerator | preproc_if | preproc_ifdef | preproc_call] }
   * ```
   *
   * Optional: `children`.
   */
  enumeratorList(
    input?:
      | Input.EnumeratorList
      | Child<"enumerator" | "preproc_call" | "preproc_if" | "preproc_ifdef">[],
  ): Built<"enumerator_list">;
  /**
   * Builds a `explicit_function_specifier`.
   *
   * ```text
   * (explicit | explicit ( expression ))
   * ```
   *
   * Optional: `children`.
   * Keywords: `explicit`.
   */
  explicitFunctionSpecifier(
    input?: Input.ExplicitFunctionSpecifier | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"explicit_function_specifier">;
  /**
   * Builds a `expression_statement`.
   *
   * ```text
   * [expression | comma_expression] ;
   * ```
   *
   * Optional: `children`.
   */
  expressionStatement(
    input?:
      | Input.ExpressionStatement
      | (Child<"comma_expression" | Kind.Expression> | Leaf | string)[],
  ): Built<"expression_statement">;
  /**
   * Builds a `extension_expression`.
   *
   * ```text
   * __extension__ expression
   * ```
   *
   * Required: `children`.
   */
  extensionExpression(
    input: Input.ExtensionExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"extension_expression">;
  /**
   * Builds a `field_declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   *
   * Required: `type`.
   * Optional: `declarator`, `defaultValue`, `children`.
   * Keywords: `virtual`.
   */
  fieldDeclaration(input: Input.FieldDeclaration): Built<"field_declaration">;
  /**
   * Builds a `field_declaration_list`.
   *
   * ```text
   * { [((field_declaration | preproc_def | preproc_function_def | preproc_call | preproc_if | preproc_ifdef) | template_declaration | function_…
   * ```
   *
   * Optional: `children`.
   */
  fieldDeclarationList(
    input?:
      | Input.FieldDeclarationList
      | (
          | Child<
              | "access_specifier"
              | "alias_declaration"
              | "declaration"
              | "field_declaration"
              | "friend_declaration"
              | "function_definition"
              | "preproc_call"
              | "preproc_def"
              | "preproc_function_def"
              | "preproc_if"
              | "preproc_ifdef"
              | "static_assert_declaration"
              | "template_declaration"
              | "type_definition"
              | "using_declaration"
            >
          | Leaf
          | string
        )[],
  ): Built<"field_declaration_list">;
  /**
   * Builds a `field_designator`.
   *
   * ```text
   * . field_identifier
   * ```
   *
   * Required: `children`.
   */
  fieldDesignator(
    input: Input.FieldDesignator | (Child<"field_identifier"> | Leaf | string)[],
  ): Built<"field_designator">;
  /**
   * Builds a `field_expression`.
   *
   * ```text
   * ‹argument› ‹operator› ‹field›
   * ```
   *
   * Required: `argument`, `field`, `operator`.
   */
  fieldExpression(input: Input.FieldExpression): Built<"field_expression">;
  /**
   * Builds a `field_initializer`.
   *
   * ```text
   * (field_identifier | template_method | qualified_identifier) (initializer_list | argument_list) [...]
   * ```
   *
   * Optional: `children`.
   * Keywords: `...`.
   */
  fieldInitializer(
    input?:
      | Input.FieldInitializer
      | (
          | Child<
              | "argument_list"
              | "field_identifier"
              | "initializer_list"
              | "qualified_identifier"
              | "template_method"
            >
          | Leaf
          | string
        )[],
  ): Built<"field_initializer">;
  /**
   * Builds a `field_initializer_list`.
   *
   * ```text
   * : field_initializer [, field_initializer…]
   * ```
   *
   * Required: `children`.
   */
  fieldInitializerList(
    input: Input.FieldInitializerList | Child<"field_initializer">[],
  ): Built<"field_initializer_list">;
  /**
   * Builds a `fold_expression`.
   *
   * ```text
   * ( (‹left› ‹operator› ‹right› | ‹left› (‹operator› ... + | ‹operator› ... - | ‹operator› ... * | ‹operator› ... / | ‹operator› ... % | ‹oper…
   * ```
   *
   * Required: `left`, `operator`, `right`.
   * Keywords: `*`, `...`, `and`, `bitand`, `bitor`, `not_eq`, `or`, `xor`.
   */
  foldExpression(input: Input.FoldExpression): Built<"fold_expression">;
  /**
   * Builds a `for_range_loop`.
   *
   * ```text
   * for ( [‹initializer›] [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | v…
   * ```
   *
   * Required: `body`, `declarator`, `type`.
   * Optional: `initializer`, `right`, `children`.
   * Keywords: `virtual`.
   */
  forRangeLoop(input: Input.ForRangeLoop): Built<"for_range_loop">;
  /**
   * Builds a `for_statement`.
   *
   * ```text
   * for ( (‹initializer› | [‹initializer›] ;) [‹condition›] ; [‹update›] ) ‹body›
   * ```
   *
   * Required: `body`.
   * Optional: `condition`, `initializer`, `update`.
   */
  forStatement(input: Input.ForStatement): Built<"for_statement">;
  /**
   * Builds a `friend_declaration`.
   *
   * ```text
   * [constexpr] friend (declaration | function_definition | [class | struct | union] (type_identifier | template_type | qualified_identifier) ;)
   * ```
   *
   * Required: `children`.
   * Keywords: `class`, `constexpr`, `struct`, `union`.
   */
  friendDeclaration(
    input:
      | Input.FriendDeclaration
      | (
          | Child<
              | "declaration"
              | "function_definition"
              | "qualified_identifier"
              | "template_type"
              | "type_identifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"friend_declaration">;
  /**
   * Builds a `function_declarator`.
   *
   * ```text
   * ‹declarator› ‹parameters› [attribute_specifier… [type_qualifier…] | [attribute_specifier…] type_qualifier…] [ref_qualifier] [noexcept | thr…
   * ```
   *
   * Required: `declarator`.
   * Optional: `parameters`, `children`.
   */
  functionDeclarator(input: Input.FunctionDeclarator): Built<"function_declarator">;
  /**
   * Builds a `function_definition`.
   *
   * ```text
   * [ms_call_modifier] [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virt…
   * ```
   *
   * Required: `declarator`.
   * Optional: `body`, `type`, `children`.
   * Keywords: `virtual`.
   */
  functionDefinition(input: Input.FunctionDefinition): Built<"function_definition">;
  /**
   * Builds a `generic_expression`.
   *
   * ```text
   * _Generic ( expression , type_descriptor : expression [, type_descriptor : expression…] )
   * ```
   *
   * Required: `children`.
   */
  genericExpression(
    input: Input.GenericExpression | (Child<Kind.Expression | "type_descriptor"> | Leaf | string)[],
  ): Built<"generic_expression">;
  /**
   * Builds a `gnu_asm_clobber_list`.
   *
   * ```text
   * : [‹register› [, ‹register›…]]
   * ```
   *
   * Optional: `register`.
   */
  gnuAsmClobberList(input?: Input.GnuAsmClobberList): Built<"gnu_asm_clobber_list">;
  /**
   * Builds a `gnu_asm_expression`.
   *
   * ```text
   * (asm | __asm__ | __asm) [gnu_asm_qualifier…] ( ‹assemblyCode› [‹outputOperands› [‹inputOperands› [‹clobbers› [‹gotoLabels›]]]] )
   * ```
   *
   * Required: `assemblyCode`.
   * Optional: `clobbers`, `gotoLabels`, `inputOperands`, `outputOperands`, `children`.
   * Keywords: `__asm`, `__asm__`, `asm`.
   */
  gnuAsmExpression(input: Input.GnuAsmExpression): Built<"gnu_asm_expression">;
  /**
   * Builds a `gnu_asm_goto_list`.
   *
   * ```text
   * : [‹label› [, ‹label›…]]
   * ```
   *
   * Optional: `label`.
   */
  gnuAsmGotoList(input?: Input.GnuAsmGotoList): Built<"gnu_asm_goto_list">;
  /**
   * Builds a `gnu_asm_input_operand`.
   *
   * ```text
   * [[ ‹symbol› ]] ‹constraint› ( ‹value› )
   * ```
   *
   * Required: `constraint`, `value`.
   * Optional: `symbol`.
   */
  gnuAsmInputOperand(input: Input.GnuAsmInputOperand): Built<"gnu_asm_input_operand">;
  /**
   * Builds a `gnu_asm_input_operand_list`.
   *
   * ```text
   * : [‹operand› [, ‹operand›…]]
   * ```
   *
   * Optional: `operand`.
   */
  gnuAsmInputOperandList(input?: Input.GnuAsmInputOperandList): Built<"gnu_asm_input_operand_list">;
  /**
   * Builds a `gnu_asm_output_operand`.
   *
   * ```text
   * [[ ‹symbol› ]] ‹constraint› ( ‹value› )
   * ```
   *
   * Required: `constraint`, `value`.
   * Optional: `symbol`.
   */
  gnuAsmOutputOperand(input: Input.GnuAsmOutputOperand): Built<"gnu_asm_output_operand">;
  /**
   * Builds a `gnu_asm_output_operand_list`.
   *
   * ```text
   * : [‹operand› [, ‹operand›…]]
   * ```
   *
   * Optional: `operand`.
   */
  gnuAsmOutputOperandList(
    input?: Input.GnuAsmOutputOperandList,
  ): Built<"gnu_asm_output_operand_list">;
  /**
   * A `gnu_asm_qualifier`, from its text.
   *
   * ```text
   * (volatile | __volatile__ | inline | goto)
   * ```
   */
  gnuAsmQualifier(text?: string): Built<"gnu_asm_qualifier">;
  /**
   * Builds a `goto_statement`.
   *
   * ```text
   * goto ‹label› ;
   * ```
   *
   * Required: `label`.
   */
  gotoStatement(input: Input.GotoStatement): Built<"goto_statement">;
  /**
   * Builds a `if_statement`.
   *
   * ```text
   * if [constexpr] ‹condition› ‹consequence› [‹alternative›]
   * ```
   *
   * Required: `condition`, `consequence`.
   * Optional: `alternative`.
   * Keywords: `constexpr`.
   */
  ifStatement(input: Input.IfStatement): Built<"if_statement">;
  /**
   * Builds a `init_declarator`.
   *
   * ```text
   * (‹declarator› = ‹value› | ‹declarator› ‹value›)
   * ```
   *
   * Required: `declarator`.
   * Optional: `value`.
   */
  initDeclarator(input: Input.InitDeclarator): Built<"init_declarator">;
  /**
   * Builds a `init_statement`.
   *
   * ```text
   * (alias_declaration | type_definition | declaration | expression_statement)
   * ```
   *
   * Required: `children`.
   */
  initStatement(
    input:
      | Input.InitStatement
      | Child<"alias_declaration" | "declaration" | "expression_statement" | "type_definition">[],
  ): Built<"init_statement">;
  /**
   * Builds a `initializer_list`.
   *
   * ```text
   * { [(initializer_pair | expression | initializer_list) [, (initializer_pair | expression | initializer_list)…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  initializerList(
    input?:
      | Input.InitializerList
      | (Child<Kind.Expression | "initializer_list" | "initializer_pair"> | Leaf | string)[],
  ): Built<"initializer_list">;
  /**
   * Builds a `initializer_pair`.
   *
   * ```text
   * (‹designator› = ‹value› | ‹designator› : ‹value›)
   * ```
   *
   * Required: `designator`.
   * Optional: `value`.
   */
  initializerPair(input: Input.InitializerPair): Built<"initializer_pair">;
  /**
   * Builds a `labeled_statement`.
   *
   * ```text
   * ‹label› : (declaration | statement)
   * ```
   *
   * Required: `label`, `children`.
   */
  labeledStatement(input: Input.LabeledStatement): Built<"labeled_statement">;
  /**
   * Builds a `lambda_capture_initializer`.
   *
   * ```text
   * [&] [...] ‹left› = ‹right›
   * ```
   *
   * Required: `left`, `right`.
   * Keywords: `...`.
   */
  lambdaCaptureInitializer(
    input: Input.LambdaCaptureInitializer,
  ): Built<"lambda_capture_initializer">;
  /**
   * Builds a `lambda_capture_specifier`.
   *
   * ```text
   * [ (lambda_default_capture | [([*] this | [&] (identifier | qualified_identifier | parameter_pack_expansion) | lambda_capture_initializer) […
   * ```
   *
   * Optional: `children`.
   * Keywords: `*`.
   */
  lambdaCaptureSpecifier(
    input?:
      | Input.LambdaCaptureSpecifier
      | (
          | Child<
              | "identifier"
              | "lambda_capture_initializer"
              | "lambda_default_capture"
              | "parameter_pack_expansion"
              | "qualified_identifier"
              | "this"
            >
          | Leaf
          | string
        )[],
  ): Built<"lambda_capture_specifier">;
  /**
   * A `lambda_default_capture`, from its text.
   *
   * ```text
   * (= | &)
   * ```
   */
  lambdaDefaultCapture(text?: string): Built<"lambda_default_capture">;
  /**
   * Builds a `lambda_expression`.
   *
   * ```text
   * ‹captures› [‹templateParameters› [‹constraint›]] [‹declarator›] ‹body›
   * ```
   *
   * Optional: `body`, `captures`, `constraint`, `declarator`, `templateParameters`.
   */
  lambdaExpression(input?: Input.LambdaExpression): Built<"lambda_expression">;
  /**
   * Builds a `linkage_specification`.
   *
   * ```text
   * extern ‹value› ‹body›
   * ```
   *
   * Required: `value`.
   * Optional: `body`.
   */
  linkageSpecification(input: Input.LinkageSpecification): Built<"linkage_specification">;
  /**
   * Builds a `ms_based_modifier`.
   *
   * ```text
   * __based argument_list
   * ```
   *
   * Optional: `children`.
   */
  msBasedModifier(
    input?: Input.MsBasedModifier | Child<"argument_list">[],
  ): Built<"ms_based_modifier">;
  /**
   * A `ms_call_modifier`, from its text.
   *
   * ```text
   * (__cdecl | __clrcall | __stdcall | __fastcall | __thiscall | __vectorcall)
   * ```
   */
  msCallModifier(text?: string): Built<"ms_call_modifier">;
  /**
   * Builds a `ms_declspec_modifier`.
   *
   * ```text
   * __declspec ( identifier )
   * ```
   *
   * Required: `children`.
   */
  msDeclspecModifier(
    input: Input.MsDeclspecModifier | (Child<"identifier"> | Leaf | string)[],
  ): Built<"ms_declspec_modifier">;
  /**
   * Builds a `ms_pointer_modifier`.
   *
   * ```text
   * (ms_unaligned_ptr_modifier | ms_restrict_modifier | ms_unsigned_ptr_modifier | ms_signed_ptr_modifier)
   * ```
   *
   * Required: `children`.
   */
  msPointerModifier(
    input:
      | Input.MsPointerModifier
      | (
          | Child<
              | "ms_restrict_modifier"
              | "ms_signed_ptr_modifier"
              | "ms_unaligned_ptr_modifier"
              | "ms_unsigned_ptr_modifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"ms_pointer_modifier">;
  /**
   * A `ms_unaligned_ptr_modifier`, from its text.
   *
   * ```text
   * (_unaligned | __unaligned)
   * ```
   */
  msUnalignedPtrModifier(text?: string): Built<"ms_unaligned_ptr_modifier">;
  /**
   * Builds a `namespace_alias_definition`.
   *
   * ```text
   * namespace ‹name› = (namespace_identifier | nested_namespace_specifier) ;
   * ```
   *
   * Required: `name`, `children`.
   */
  namespaceAliasDefinition(
    input: Input.NamespaceAliasDefinition,
  ): Built<"namespace_alias_definition">;
  /**
   * Builds a `namespace_definition`.
   *
   * ```text
   * [inline] namespace [attribute_declaration] [‹name›] ‹body›
   * ```
   *
   * Optional: `body`, `name`, `children`.
   * Keywords: `inline`.
   */
  namespaceDefinition(
    input?: Input.NamespaceDefinition | Child<"attribute_declaration">[],
  ): Built<"namespace_definition">;
  /**
   * Builds a `nested_namespace_specifier`.
   *
   * ```text
   * [[inline] namespace_identifier] :: (nested_namespace_specifier | [inline] namespace_identifier)
   * ```
   *
   * Optional: `children`.
   * Keywords: `inline`.
   */
  nestedNamespaceSpecifier(
    input?:
      | Input.NestedNamespaceSpecifier
      | (Child<"namespace_identifier" | "nested_namespace_specifier"> | Leaf | string)[],
  ): Built<"nested_namespace_specifier">;
  /**
   * Builds a `new_declarator`.
   *
   * ```text
   * [ ‹length› ] [new_declarator]
   * ```
   *
   * Required: `length`.
   * Optional: `children`.
   */
  newDeclarator(input: Input.NewDeclarator): Built<"new_declarator">;
  /**
   * Builds a `new_expression`.
   *
   * ```text
   * [::] new [‹placement›] ‹type› [‹declarator›] [‹arguments›]
   * ```
   *
   * Required: `type`.
   * Optional: `arguments`, `declarator`, `placement`.
   */
  newExpression(input: Input.NewExpression): Built<"new_expression">;
  /**
   * Builds a `noexcept`.
   *
   * ```text
   * noexcept [ [expression] ]
   * ```
   *
   * Optional: `children`.
   */
  noexcept(input?: Input.Noexcept | (Child<Kind.Expression> | Leaf | string)[]): Built<"noexcept">;
  /**
   * A `null`, from its text.
   *
   * ```text
   * (NULL | nullptr)
   * ```
   */
  null(text?: string): Built<"null">;
  /**
   * Builds a `offsetof_expression`.
   *
   * ```text
   * offsetof ( ‹type› , ‹member› )
   * ```
   *
   * Required: `member`, `type`.
   */
  offsetofExpression(input: Input.OffsetofExpression): Built<"offsetof_expression">;
  /**
   * Builds a `operator_cast`.
   *
   * ```text
   * operator [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹ty…
   * ```
   *
   * Required: `declarator`, `type`.
   * Optional: `children`.
   * Keywords: `virtual`.
   */
  operatorCast(input: Input.OperatorCast): Built<"operator_cast">;
  /**
   * Builds a `operator_name`.
   *
   * ```text
   * operator (co_await | + | - | * | / | % | ^ | & | | | ~ | ! | = | < | > | += | -= | *= | /= | %= | ^= | &= | |= | << | >> | >>= | <<= | == |…
   * ```
   *
   * Optional: `children`.
   * Keywords: `!`, `*`, `and`, `and_eq`, `bitand`, `bitor`, `co_await`, `compl`, `new []`, `not`, `not_eq`, `or`, `or_eq`, `xor`, `xor_eq`.
   */
  operatorName(
    input?: Input.OperatorName | (Child<"identifier"> | Leaf | string)[],
  ): Built<"operator_name">;
  /**
   * Builds a `optional_parameter_declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   *
   * Required: `defaultValue`, `type`.
   * Optional: `declarator`, `children`.
   * Keywords: `virtual`.
   */
  optionalParameterDeclaration(
    input: Input.OptionalParameterDeclaration,
  ): Built<"optional_parameter_declaration">;
  /**
   * Builds a `optional_type_parameter_declaration`.
   *
   * ```text
   * (typename | class) [‹name›] = ‹defaultType›
   * ```
   *
   * Required: `defaultType`.
   * Optional: `name`.
   * Keywords: `class`, `typename`.
   */
  optionalTypeParameterDeclaration(
    input: Input.OptionalTypeParameterDeclaration,
  ): Built<"optional_type_parameter_declaration">;
  /**
   * Builds a `parameter_declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   *
   * Required: `type`.
   * Optional: `declarator`, `children`.
   * Keywords: `virtual`.
   */
  parameterDeclaration(input: Input.ParameterDeclaration): Built<"parameter_declaration">;
  /**
   * Builds a `parameter_list`.
   *
   * ```text
   * ( [(parameter_declaration | optional_parameter_declaration | variadic_parameter_declaration | ...) [, (parameter_declaration | optional_par…
   * ```
   *
   * Optional: `children`.
   * Keywords: `...`.
   */
  parameterList(
    input?:
      | Input.ParameterList
      | Child<
          | "optional_parameter_declaration"
          | "parameter_declaration"
          | "variadic_parameter_declaration"
        >[],
  ): Built<"parameter_list">;
  /**
   * Builds a `parameter_pack_expansion`.
   *
   * ```text
   * ‹pattern› ...
   * ```
   *
   * Required: `pattern`.
   */
  parameterPackExpansion(input: Input.ParameterPackExpansion): Built<"parameter_pack_expansion">;
  /**
   * Builds a `parenthesized_declarator`.
   *
   * ```text
   * ( [ms_call_modifier] )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedDeclarator(
    input:
      | Input.ParenthesizedDeclarator
      | (
          | Child<Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator | "ms_call_modifier">
          | Leaf
          | string
        )[],
  ): Built<"parenthesized_declarator">;
  /**
   * Builds a `parenthesized_expression`.
   *
   * ```text
   * (( (expression | comma_expression | compound_statement) ) | ( assignment_expression ))
   * ```
   *
   * Optional: `children`.
   */
  parenthesizedExpression(
    input?:
      | Input.ParenthesizedExpression
      | (
          | Child<"comma_expression" | "compound_statement" | Kind.Expression | "preproc_defined">
          | Leaf
          | string
        )[],
  ): Built<"parenthesized_expression">;
  /**
   * Builds a `placeholder_type_specifier`.
   *
   * ```text
   * [‹constraint›] (auto | decltype)
   * ```
   *
   * Required: `children`.
   * Optional: `constraint`.
   */
  placeholderTypeSpecifier(
    input: Input.PlaceholderTypeSpecifier | (Child<"auto" | "decltype"> | Leaf | string)[],
  ): Built<"placeholder_type_specifier">;
  /**
   * Builds a `pointer_declarator`.
   *
   * ```text
   * [ms_based_modifier] * [ms_pointer_modifier…] [type_qualifier…] ‹declarator›
   * ```
   *
   * Required: `declarator`.
   * Optional: `children`.
   */
  pointerDeclarator(input: Input.PointerDeclarator): Built<"pointer_declarator">;
  /**
   * Builds a `pointer_expression`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   *
   * Required: `argument`, `operator`.
   */
  pointerExpression(input: Input.PointerExpression): Built<"pointer_expression">;
  /**
   * Builds a `pointer_type_declarator`.
   *
   * ```text
   * [ms_based_modifier] * [ms_pointer_modifier…] [type_qualifier…] ‹declarator›
   * ```
   *
   * Required: `declarator`.
   * Optional: `children`.
   */
  pointerTypeDeclarator(input: Input.PointerTypeDeclarator): Built<"pointer_type_declarator">;
  /**
   * Builds a `preproc_call`.
   *
   * ```text
   * ‹directive› [‹argument›] ‹text›
   * ```
   *
   * Required: `directive`.
   * Optional: `argument`.
   */
  preprocCall(input: Input.PreprocCall): Built<"preproc_call">;
  /**
   * Builds a `preproc_def`.
   *
   * ```text
   * #define ‹name› [‹value›] ‹text›
   * ```
   *
   * Required: `name`.
   * Optional: `value`.
   */
  preprocDef(input: Input.PreprocDef): Built<"preproc_def">;
  /**
   * Builds a `preproc_defined`.
   *
   * ```text
   * (defined ( identifier ) | defined identifier)
   * ```
   *
   * Required: `children`.
   * Keywords: `defined`.
   */
  preprocDefined(
    input: Input.PreprocDefined | (Child<"identifier"> | Leaf | string)[],
  ): Built<"preproc_defined">;
  /**
   * Builds a `preproc_elif`.
   *
   * ```text
   * #elif ‹condition› [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_s…
   * ```
   *
   * Required: `condition`.
   * Optional: `alternative`, `children`.
   */
  preprocElif(input: Input.PreprocElif): Built<"preproc_elif">;
  /**
   * Builds a `preproc_elifdef`.
   *
   * ```text
   * (#elifdef | #elifndef) ‹name› [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definit…
   * ```
   *
   * Required: `name`.
   * Optional: `alternative`, `children`.
   * Keywords: `#elifdef`, `#elifndef`.
   */
  preprocElifdef(input: Input.PreprocElifdef): Built<"preproc_elifdef">;
  /**
   * Builds a `preproc_else`.
   *
   * ```text
   * #else [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_specifier ; |…
   * ```
   *
   * Optional: `children`.
   */
  preprocElse(
    input?:
      | Input.PreprocElse
      | (
          | Child<
              | "access_specifier"
              | "alias_declaration"
              | "concept_definition"
              | "declaration"
              | "enumerator"
              | "field_declaration"
              | "friend_declaration"
              | "function_definition"
              | "linkage_specification"
              | "namespace_alias_definition"
              | "namespace_definition"
              | "preproc_call"
              | "preproc_def"
              | "preproc_function_def"
              | "preproc_if"
              | "preproc_ifdef"
              | "preproc_include"
              | Kind.Statement
              | "static_assert_declaration"
              | "template_declaration"
              | "template_instantiation"
              | "type_definition"
              | Kind.TypeSpecifier
              | "using_declaration"
            >
          | Leaf
          | string
        )[],
  ): Built<"preproc_else">;
  /**
   * Builds a `preproc_function_def`.
   *
   * ```text
   * #define ‹name› ‹parameters› [‹value›] ‹text›
   * ```
   *
   * Required: `name`.
   * Optional: `parameters`, `value`.
   */
  preprocFunctionDef(input: Input.PreprocFunctionDef): Built<"preproc_function_def">;
  /**
   * Builds a `preproc_if`.
   *
   * ```text
   * #if ‹condition› [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_spe…
   * ```
   *
   * Required: `condition`.
   * Optional: `alternative`, `children`.
   */
  preprocIf(input: Input.PreprocIf): Built<"preproc_if">;
  /**
   * Builds a `preproc_ifdef`.
   *
   * ```text
   * (#ifdef | #ifndef) ‹name› [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition …
   * ```
   *
   * Required: `name`.
   * Optional: `alternative`, `children`.
   * Keywords: `#ifdef`, `#ifndef`.
   */
  preprocIfdef(input: Input.PreprocIfdef): Built<"preproc_ifdef">;
  /**
   * Builds a `preproc_include`.
   *
   * ```text
   * #include ‹path› ‹text›
   * ```
   *
   * Required: `path`.
   */
  preprocInclude(input: Input.PreprocInclude): Built<"preproc_include">;
  /**
   * Builds a `preproc_params`.
   *
   * ```text
   * ( [(identifier | ...) [, (identifier | ...)…]] )
   * ```
   *
   * Optional: `children`.
   * Keywords: `...`.
   */
  preprocParams(
    input?: Input.PreprocParams | (Child<"identifier"> | Leaf | string)[],
  ): Built<"preproc_params">;
  /**
   * A `pure_virtual_clause`, from its text.
   *
   * ```text
   * = ‹text› ;
   * ```
   */
  pureVirtualClause(text?: string): Built<"pure_virtual_clause">;
  /**
   * Builds a `qualified_identifier`.
   *
   * ```text
   * [‹scope›] :: ‹name›
   * ```
   *
   * Required: `name`.
   * Optional: `scope`.
   */
  qualifiedIdentifier(input: Input.QualifiedIdentifier): Built<"qualified_identifier">;
  /**
   * Builds a `raw_string_literal`.
   *
   * ```text
   * (R" | LR" | uR" | UR" | u8R") (‹delimiter› ( ) | ( )) "
   * ```
   *
   * Required: `children`.
   * Optional: `delimiter`.
   * Keywords: `LR"`, `R"`, `UR"`, `u8R"`, `uR"`.
   */
  rawStringLiteral(
    input:
      | Input.RawStringLiteral
      | (Child<"raw_string_content" | "raw_string_delimiter"> | Leaf | string)[],
  ): Built<"raw_string_literal">;
  /**
   * A `ref_qualifier`, from its text.
   *
   * ```text
   * (& | &&)
   * ```
   */
  refQualifier(text?: string): Built<"ref_qualifier">;
  /**
   * Builds a `reference_declarator`.
   *
   * ```text
   * (& | &&)
   * ```
   *
   * Required: `children`.
   */
  referenceDeclarator(
    input:
      | Input.ReferenceDeclarator
      | (
          | Child<
              Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator | "variadic_declarator"
            >
          | Leaf
          | string
        )[],
  ): Built<"reference_declarator">;
  /**
   * Builds a `requirement_seq`.
   *
   * ```text
   * { [(simple_requirement | type_requirement | compound_requirement)…] }
   * ```
   *
   * Optional: `children`.
   */
  requirementSeq(
    input?:
      | Input.RequirementSeq
      | Child<"compound_requirement" | "simple_requirement" | "type_requirement">[],
  ): Built<"requirement_seq">;
  /**
   * Builds a `requires_clause`.
   *
   * ```text
   * requires ‹constraint›
   * ```
   *
   * Required: `constraint`.
   */
  requiresClause(input: Input.RequiresClause): Built<"requires_clause">;
  /**
   * Builds a `requires_expression`.
   *
   * ```text
   * requires [‹parameters›] ‹requirements›
   * ```
   *
   * Optional: `parameters`, `requirements`.
   */
  requiresExpression(input?: Input.RequiresExpression): Built<"requires_expression">;
  /**
   * Builds a `return_statement`.
   *
   * ```text
   * (return [expression | comma_expression] ; | return initializer_list ;)
   * ```
   *
   * Optional: `children`.
   * Keywords: `return`.
   */
  returnStatement(
    input?:
      | Input.ReturnStatement
      | (Child<"comma_expression" | Kind.Expression | "initializer_list"> | Leaf | string)[],
  ): Built<"return_statement">;
  /**
   * Builds a `seh_except_clause`.
   *
   * ```text
   * __except ‹filter› ‹body›
   * ```
   *
   * Required: `filter`.
   * Optional: `body`.
   */
  sehExceptClause(input: Input.SehExceptClause): Built<"seh_except_clause">;
  /**
   * Builds a `seh_finally_clause`.
   *
   * ```text
   * __finally ‹body›
   * ```
   *
   * Optional: `body`.
   */
  sehFinallyClause(input?: Input.SehFinallyClause): Built<"seh_finally_clause">;
  /**
   * A `seh_leave_statement`, from its text.
   *
   * ```text
   * __leave ;
   * ```
   */
  sehLeaveStatement(text?: string): Built<"seh_leave_statement">;
  /**
   * Builds a `seh_try_statement`.
   *
   * ```text
   * __try ‹body› (seh_except_clause | seh_finally_clause)
   * ```
   *
   * Required: `children`.
   * Optional: `body`.
   */
  sehTryStatement(
    input: Input.SehTryStatement | Child<"seh_except_clause" | "seh_finally_clause">[],
  ): Built<"seh_try_statement">;
  /**
   * Builds a `simple_requirement`.
   *
   * ```text
   * expression_statement
   * ```
   *
   * Optional: `children`.
   */
  simpleRequirement(
    input?:
      | Input.SimpleRequirement
      | (Child<"comma_expression" | Kind.Expression> | Leaf | string)[],
  ): Built<"simple_requirement">;
  /**
   * Builds a `sized_type_specifier`.
   *
   * ```text
   * ([(signed | unsigned | long | short)…] [‹type›] (signed | unsigned | long | short)… | (signed | unsigned | long | short)… [type_qualifier…]…
   * ```
   *
   * Optional: `type`, `children`.
   * Keywords: `long`, `short`, `signed`, `unsigned`.
   */
  sizedTypeSpecifier(
    input?: Input.SizedTypeSpecifier | Child<"type_qualifier">[],
  ): Built<"sized_type_specifier">;
  /**
   * Builds a `sizeof_expression`.
   *
   * ```text
   * (sizeof (‹value› | ( ‹type› )) | sizeof ... ( ‹value› ))
   * ```
   *
   * Optional: `type`, `value`.
   * Keywords: `...`, `sizeof`.
   */
  sizeofExpression(input?: Input.SizeofExpression): Built<"sizeof_expression">;
  /**
   * Builds a `static_assert_declaration`.
   *
   * ```text
   * static_assert ( ‹condition› [, ‹message›] ) ;
   * ```
   *
   * Required: `condition`.
   * Optional: `message`.
   */
  staticAssertDeclaration(input: Input.StaticAssertDeclaration): Built<"static_assert_declaration">;
  /**
   * A `storage_class_specifier`, from its text.
   *
   * ```text
   * (extern | static | register | inline | __inline | __inline__ | __forceinline | thread_local | __thread)
   * ```
   */
  storageClassSpecifier(text?: string): Built<"storage_class_specifier">;
  /**
   * Builds a `string_literal`.
   *
   * ```text
   * (L" | u" | U" | u8" | ") [(string_content | escape_sequence)…] "
   * ```
   *
   * Optional: `children`.
   * Keywords: `L"`, `U"`, `u"`, `u8"`.
   */
  stringLiteral(
    input?: Input.StringLiteral | (Child<"escape_sequence" | "string_content"> | Leaf | string)[],
  ): Built<"string_literal">;
  /**
   * Builds a `struct_specifier`.
   *
   * ```text
   * struct [(attribute_specifier | alignas_qualifier)…] [ms_declspec_modifier] [attribute_declaration…] (‹name› | [‹name›] [virtual_specifier] …
   * ```
   *
   * Optional: `body`, `name`, `children`.
   */
  structSpecifier(
    input?:
      | Input.StructSpecifier
      | (
          | Child<
              | "alignas_qualifier"
              | "attribute_declaration"
              | "attribute_specifier"
              | "base_class_clause"
              | "ms_declspec_modifier"
              | "virtual_specifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"struct_specifier">;
  /**
   * Builds a `structured_binding_declarator`.
   *
   * ```text
   * [ identifier [, identifier…] ]
   * ```
   *
   * Required: `children`.
   */
  structuredBindingDeclarator(
    input: Input.StructuredBindingDeclarator | (Child<"identifier"> | Leaf | string)[],
  ): Built<"structured_binding_declarator">;
  /**
   * Builds a `subscript_argument_list`.
   *
   * ```text
   * [ [(expression | initializer_list) [, (expression | initializer_list)…]] ]
   * ```
   *
   * Optional: `children`.
   */
  subscriptArgumentList(
    input?:
      | Input.SubscriptArgumentList
      | (Child<Kind.Expression | "initializer_list"> | Leaf | string)[],
  ): Built<"subscript_argument_list">;
  /**
   * Builds a `subscript_designator`.
   *
   * ```text
   * [ expression ]
   * ```
   *
   * Required: `children`.
   */
  subscriptDesignator(
    input: Input.SubscriptDesignator | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"subscript_designator">;
  /**
   * Builds a `subscript_expression`.
   *
   * ```text
   * ‹argument› ‹indices›
   * ```
   *
   * Required: `argument`.
   * Optional: `indices`.
   */
  subscriptExpression(input: Input.SubscriptExpression): Built<"subscript_expression">;
  /**
   * Builds a `subscript_range_designator`.
   *
   * ```text
   * [ ‹start› ... ‹end› ]
   * ```
   *
   * Required: `end`, `start`.
   */
  subscriptRangeDesignator(
    input: Input.SubscriptRangeDesignator,
  ): Built<"subscript_range_designator">;
  /**
   * Builds a `switch_statement`.
   *
   * ```text
   * switch ‹condition› ‹body›
   * ```
   *
   * Required: `condition`.
   * Optional: `body`.
   */
  switchStatement(input: Input.SwitchStatement): Built<"switch_statement">;
  /**
   * Builds a `template_argument_list`.
   *
   * ```text
   * < [(type_descriptor | parameter_pack_expansion | expression) [, (type_descriptor | parameter_pack_expansion | expression)…]] >
   * ```
   *
   * Optional: `children`.
   */
  templateArgumentList(
    input?:
      | Input.TemplateArgumentList
      | (Child<Kind.Expression | "type_descriptor"> | Leaf | string)[],
  ): Built<"template_argument_list">;
  /**
   * Builds a `template_declaration`.
   *
   * ```text
   * template ‹parameters› [requires_clause] (type_specifier ; | alias_declaration | declaration | template_declaration | function_definition | …
   * ```
   *
   * Required: `children`.
   * Optional: `parameters`.
   */
  templateDeclaration(
    input:
      | Input.TemplateDeclaration
      | (
          | Child<
              | "alias_declaration"
              | "concept_definition"
              | "declaration"
              | "friend_declaration"
              | "function_definition"
              | "requires_clause"
              | "template_declaration"
              | Kind.TypeSpecifier
            >
          | Leaf
          | string
        )[],
  ): Built<"template_declaration">;
  /**
   * Builds a `template_function`.
   *
   * ```text
   * ‹name› ‹arguments›
   * ```
   *
   * Required: `name`.
   * Optional: `arguments`.
   */
  templateFunction(input: Input.TemplateFunction): Built<"template_function">;
  /**
   * Builds a `template_instantiation`.
   *
   * ```text
   * template [[((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹t…
   * ```
   *
   * Required: `declarator`.
   * Optional: `type`, `children`.
   * Keywords: `virtual`.
   */
  templateInstantiation(input: Input.TemplateInstantiation): Built<"template_instantiation">;
  /**
   * Builds a `template_method`.
   *
   * ```text
   * ‹name› ‹arguments›
   * ```
   *
   * Required: `name`.
   * Optional: `arguments`.
   */
  templateMethod(input: Input.TemplateMethod): Built<"template_method">;
  /**
   * Builds a `template_parameter_list`.
   *
   * ```text
   * < [(parameter_declaration | optional_parameter_declaration | type_parameter_declaration | variadic_parameter_declaration | variadic_type_pa…
   * ```
   *
   * Optional: `children`.
   */
  templateParameterList(
    input?:
      | Input.TemplateParameterList
      | Child<
          | "optional_parameter_declaration"
          | "optional_type_parameter_declaration"
          | "parameter_declaration"
          | "template_template_parameter_declaration"
          | "type_parameter_declaration"
          | "variadic_parameter_declaration"
          | "variadic_type_parameter_declaration"
        >[],
  ): Built<"template_parameter_list">;
  /**
   * Builds a `template_template_parameter_declaration`.
   *
   * ```text
   * template ‹parameters› (type_parameter_declaration | variadic_type_parameter_declaration | optional_type_parameter_declaration)
   * ```
   *
   * Required: `children`.
   * Optional: `parameters`.
   */
  templateTemplateParameterDeclaration(
    input:
      | Input.TemplateTemplateParameterDeclaration
      | Child<
          | "optional_type_parameter_declaration"
          | "type_parameter_declaration"
          | "variadic_type_parameter_declaration"
        >[],
  ): Built<"template_template_parameter_declaration">;
  /**
   * Builds a `template_type`.
   *
   * ```text
   * ‹name› ‹arguments›
   * ```
   *
   * Required: `name`.
   * Optional: `arguments`.
   */
  templateType(input: Input.TemplateType): Built<"template_type">;
  /**
   * Builds a `throw_specifier`.
   *
   * ```text
   * throw ( [type_descriptor [, type_descriptor…]] )
   * ```
   *
   * Optional: `children`.
   */
  throwSpecifier(
    input?: Input.ThrowSpecifier | Child<"type_descriptor">[],
  ): Built<"throw_specifier">;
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
   * Builds a `trailing_return_type`.
   *
   * ```text
   * -> type_descriptor
   * ```
   *
   * Required: `children`.
   */
  trailingReturnType(
    input: Input.TrailingReturnType | Child<"type_descriptor">[],
  ): Built<"trailing_return_type">;
  /**
   * Builds a `translation_unit`.
   *
   * ```text
   * [(function_definition | linkage_specification | declaration | ((case_statement | attributed_statement | labeled_statement | compound_statem…
   * ```
   *
   * Optional: `children`.
   */
  translationUnit(
    input?:
      | Input.TranslationUnit
      | (
          | Child<
              | "alias_declaration"
              | "attributed_statement"
              | "break_statement"
              | "case_statement"
              | "co_return_statement"
              | "co_yield_statement"
              | "compound_statement"
              | "concept_definition"
              | "continue_statement"
              | "declaration"
              | "do_statement"
              | "expression_statement"
              | "for_range_loop"
              | "for_statement"
              | "function_definition"
              | "goto_statement"
              | "if_statement"
              | "labeled_statement"
              | "linkage_specification"
              | "namespace_alias_definition"
              | "namespace_definition"
              | "preproc_call"
              | "preproc_def"
              | "preproc_function_def"
              | "preproc_if"
              | "preproc_ifdef"
              | "preproc_include"
              | "return_statement"
              | "static_assert_declaration"
              | "switch_statement"
              | "template_declaration"
              | "template_instantiation"
              | "throw_statement"
              | "try_statement"
              | "type_definition"
              | Kind.TypeSpecifier
              | "using_declaration"
              | "while_statement"
            >
          | Leaf
          | string
        )[],
  ): Built<"translation_unit">;
  /**
   * Builds a `try_statement`.
   *
   * ```text
   * try ‹body› catch_clause…
   * ```
   *
   * Required: `children`.
   * Optional: `body`.
   */
  tryStatement(
    input: Input.TryStatement | Child<"catch_clause" | "field_initializer_list">[],
  ): Built<"try_statement">;
  /**
   * Builds a `type_definition`.
   *
   * ```text
   * [__extension__] typedef [type_qualifier…] ‹type› [type_qualifier…] ‹declarator› [, ‹declarator›…] [attribute_specifier…] ;
   * ```
   *
   * Required: `declarator`, `type`.
   * Optional: `children`.
   * Keywords: `__extension__`.
   */
  typeDefinition(input: Input.TypeDefinition): Built<"type_definition">;
  /**
   * Builds a `type_descriptor`.
   *
   * ```text
   * [type_qualifier…] ‹type› [type_qualifier…] [‹declarator›]
   * ```
   *
   * Required: `type`.
   * Optional: `declarator`, `children`.
   */
  typeDescriptor(input: Input.TypeDescriptor): Built<"type_descriptor">;
  /**
   * Builds a `type_parameter_declaration`.
   *
   * ```text
   * (typename | class) [type_identifier]
   * ```
   *
   * Optional: `children`.
   * Keywords: `class`, `typename`.
   */
  typeParameterDeclaration(
    input?: Input.TypeParameterDeclaration | (Child<"type_identifier"> | Leaf | string)[],
  ): Built<"type_parameter_declaration">;
  /**
   * Builds a `type_qualifier`.
   *
   * ```text
   * ((const | constexpr | volatile | restrict | __restrict__ | __extension__ | _Atomic | _Noreturn | noreturn | _Nonnull | alignas_qualifier) |…
   * ```
   *
   * Optional: `children`.
   * Keywords: `_Atomic`, `_Nonnull`, `_Noreturn`, `__extension__`, `__restrict__`, `const`, `consteval`, `constexpr`, `constinit`, `mutable`, `noreturn`, `restrict`, `volatile`.
   */
  typeQualifier(
    input?: Input.TypeQualifier | Child<"alignas_qualifier">[],
  ): Built<"type_qualifier">;
  /**
   * Builds a `type_requirement`.
   *
   * ```text
   * typename (type_identifier | template_type | qualified_identifier)
   * ```
   *
   * Required: `children`.
   */
  typeRequirement(
    input:
      | Input.TypeRequirement
      | (Child<"qualified_identifier" | "template_type" | "type_identifier"> | Leaf | string)[],
  ): Built<"type_requirement">;
  /**
   * Builds a `unary_expression`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   *
   * Required: `argument`, `operator`.
   */
  unaryExpression(input: Input.UnaryExpression): Built<"unary_expression">;
  /**
   * Builds a `union_specifier`.
   *
   * ```text
   * union [(attribute_specifier | alignas_qualifier)…] [ms_declspec_modifier] [attribute_declaration…] (‹name› | [‹name›] [virtual_specifier] […
   * ```
   *
   * Optional: `body`, `name`, `children`.
   */
  unionSpecifier(
    input?:
      | Input.UnionSpecifier
      | (
          | Child<
              | "alignas_qualifier"
              | "attribute_declaration"
              | "attribute_specifier"
              | "base_class_clause"
              | "ms_declspec_modifier"
              | "virtual_specifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"union_specifier">;
  /**
   * Builds a `update_expression`.
   *
   * ```text
   * (‹operator› ‹argument› | ‹argument› ‹operator›)
   * ```
   *
   * Required: `argument`, `operator`.
   */
  updateExpression(input: Input.UpdateExpression): Built<"update_expression">;
  /**
   * Builds a `user_defined_literal`.
   *
   * ```text
   * (number_literal | char_literal | (string_literal | raw_string_literal | concatenated_string)) literal_suffix
   * ```
   *
   * Required: `children`.
   */
  userDefinedLiteral(
    input:
      | Input.UserDefinedLiteral
      | (
          | Child<
              | "char_literal"
              | "concatenated_string"
              | "literal_suffix"
              | "number_literal"
              | "raw_string_literal"
              | "string_literal"
            >
          | Leaf
          | string
        )[],
  ): Built<"user_defined_literal">;
  /**
   * Builds a `using_declaration`.
   *
   * ```text
   * using [namespace | enum] (identifier | qualified_identifier) ;
   * ```
   *
   * Required: `children`.
   * Keywords: `enum`, `namespace`.
   */
  usingDeclaration(
    input:
      | Input.UsingDeclaration
      | (Child<"identifier" | "qualified_identifier"> | Leaf | string)[],
  ): Built<"using_declaration">;
  /**
   * Builds a `variadic_declarator`.
   *
   * ```text
   * ... [identifier]
   * ```
   *
   * Optional: `children`.
   */
  variadicDeclarator(
    input?: Input.VariadicDeclarator | (Child<"identifier"> | Leaf | string)[],
  ): Built<"variadic_declarator">;
  /**
   * Builds a `variadic_parameter_declaration`.
   *
   * ```text
   * [((storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier) | virtual)…] ‹type› [((st…
   * ```
   *
   * Required: `declarator`, `type`.
   * Optional: `children`.
   * Keywords: `virtual`.
   */
  variadicParameterDeclaration(
    input: Input.VariadicParameterDeclaration,
  ): Built<"variadic_parameter_declaration">;
  /**
   * Builds a `variadic_type_parameter_declaration`.
   *
   * ```text
   * (typename | class) ... [type_identifier]
   * ```
   *
   * Optional: `children`.
   * Keywords: `class`, `typename`.
   */
  variadicTypeParameterDeclaration(
    input?: Input.VariadicTypeParameterDeclaration | (Child<"type_identifier"> | Leaf | string)[],
  ): Built<"variadic_type_parameter_declaration">;
  /**
   * A `virtual_specifier`, from its text.
   *
   * ```text
   * (final | override)
   * ```
   */
  virtualSpecifier(text?: string): Built<"virtual_specifier">;
  /**
   * Builds a `while_statement`.
   *
   * ```text
   * while ‹condition› ‹body›
   * ```
   *
   * Required: `body`, `condition`.
   */
  whileStatement(input: Input.WhileStatement): Built<"while_statement">;
  /** A `auto`, from its text. */
  auto(text?: string): Built<"auto">;
  /**
   * A `character`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  character(text?: string): Built<"character">;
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
  /**
   * A `false`, from its text.
   *
   * ```text
   * (FALSE | false)
   * ```
   */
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
   * A `identifier`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  identifier(text?: string): Built<"identifier">;
  /**
   * A `literal_suffix`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  literalSuffix(text?: string): Built<"literal_suffix">;
  /**
   * A `ms_restrict_modifier`, from its text.
   *
   * ```text
   * __restrict
   * ```
   */
  msRestrictModifier(text?: string): Built<"ms_restrict_modifier">;
  /**
   * A `ms_signed_ptr_modifier`, from its text.
   *
   * ```text
   * __sptr
   * ```
   */
  msSignedPtrModifier(text?: string): Built<"ms_signed_ptr_modifier">;
  /**
   * A `ms_unsigned_ptr_modifier`, from its text.
   *
   * ```text
   * __uptr
   * ```
   */
  msUnsignedPtrModifier(text?: string): Built<"ms_unsigned_ptr_modifier">;
  /**
   * A `namespace_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  namespaceIdentifier(text?: string): Built<"namespace_identifier">;
  /**
   * A `number_literal`, from its text.
   *
   * ```text
   * [‹text›] (((0b | 0B) ‹text›… [' ‹text›……] | ‹text› [‹text›…] [' ‹text›……] | (0x | 0X) ‹text›… [' ‹text›……] | 0 [‹text›…] [' ‹text›……]) [‹te…
   * ```
   */
  numberLiteral(text?: string): Built<"number_literal">;
  /**
   * A `preproc_arg`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  preprocArg(text?: string): Built<"preproc_arg">;
  /**
   * A `preproc_directive`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  preprocDirective(text?: string): Built<"preproc_directive">;
  /**
   * A `primitive_type`, from its text.
   *
   * ```text
   * (bool | char | int | float | double | void | size_t | ssize_t | ptrdiff_t | intptr_t | uintptr_t | charptr_t | nullptr_t | max_align_t | in…
   * ```
   */
  primitiveType(text?: string): Built<"primitive_type">;
  /** A `raw_string_content`, from its text. */
  rawStringContent(text?: string): Built<"raw_string_content">;
  /** A `raw_string_delimiter`, from its text. */
  rawStringDelimiter(text?: string): Built<"raw_string_delimiter">;
  /**
   * A `statement_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  statementIdentifier(text?: string): Built<"statement_identifier">;
  /**
   * A `string_content`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  stringContent(text?: string): Built<"string_content">;
  /**
   * A `system_lib_string`, from its text.
   *
   * ```text
   * < [(‹text› | \>)…] >
   * ```
   */
  systemLibString(text?: string): Built<"system_lib_string">;
  /** A `this`, from its text. */
  this(text?: string): Built<"this">;
  /**
   * A `true`, from its text.
   *
   * ```text
   * (TRUE | true)
   * ```
   */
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
