// Auto-generated from tree-sitter-c
/* eslint-disable */
/* prettier-ignore */
type cTypes = {"_abstract_declarator":{"type":"_abstract_declarator","named":true,"subtypes":[{"type":"abstract_array_declarator","named":true},{"type":"abstract_function_declarator","named":true},{"type":"abstract_parenthesized_declarator","named":true},{"type":"abstract_pointer_declarator","named":true}]},"_declarator":{"type":"_declarator","named":true,"subtypes":[{"type":"array_declarator","named":true},{"type":"attributed_declarator","named":true},{"type":"function_declarator","named":true},{"type":"identifier","named":true},{"type":"parenthesized_declarator","named":true},{"type":"pointer_declarator","named":true}]},"_field_declarator":{"type":"_field_declarator","named":true,"subtypes":[{"type":"array_declarator","named":true},{"type":"attributed_declarator","named":true},{"type":"field_identifier","named":true},{"type":"function_declarator","named":true},{"type":"parenthesized_declarator","named":true},{"type":"pointer_declarator","named":true}]},"_type_declarator":{"type":"_type_declarator","named":true,"subtypes":[{"type":"array_declarator","named":true},{"type":"attributed_declarator","named":true},{"type":"function_declarator","named":true},{"type":"parenthesized_declarator","named":true},{"type":"pointer_declarator","named":true},{"type":"primitive_type","named":true},{"type":"type_identifier","named":true}]},"expression":{"type":"expression","named":true,"subtypes":[{"type":"alignof_expression","named":true},{"type":"assignment_expression","named":true},{"type":"binary_expression","named":true},{"type":"call_expression","named":true},{"type":"cast_expression","named":true},{"type":"char_literal","named":true},{"type":"compound_literal_expression","named":true},{"type":"concatenated_string","named":true},{"type":"conditional_expression","named":true},{"type":"extension_expression","named":true},{"type":"false","named":true},{"type":"field_expression","named":true},{"type":"generic_expression","named":true},{"type":"gnu_asm_expression","named":true},{"type":"identifier","named":true},{"type":"null","named":true},{"type":"number_literal","named":true},{"type":"offsetof_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"pointer_expression","named":true},{"type":"sizeof_expression","named":true},{"type":"string_literal","named":true},{"type":"subscript_expression","named":true},{"type":"true","named":true},{"type":"unary_expression","named":true},{"type":"update_expression","named":true}]},"statement":{"type":"statement","named":true,"subtypes":[{"type":"attributed_statement","named":true},{"type":"break_statement","named":true},{"type":"case_statement","named":true},{"type":"compound_statement","named":true},{"type":"continue_statement","named":true},{"type":"do_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_statement","named":true},{"type":"goto_statement","named":true},{"type":"if_statement","named":true},{"type":"labeled_statement","named":true},{"type":"return_statement","named":true},{"type":"seh_leave_statement","named":true},{"type":"seh_try_statement","named":true},{"type":"switch_statement","named":true},{"type":"while_statement","named":true}]},"type_specifier":{"type":"type_specifier","named":true,"subtypes":[{"type":"enum_specifier","named":true},{"type":"macro_type_specifier","named":true},{"type":"primitive_type","named":true},{"type":"sized_type_specifier","named":true},{"type":"struct_specifier","named":true},{"type":"type_identifier","named":true},{"type":"union_specifier","named":true}]},"abstract_array_declarator":{"type":"abstract_array_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true}]},"size":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"type_qualifier","named":true}]}},"abstract_function_declarator":{"type":"abstract_function_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]}}},"abstract_parenthesized_declarator":{"type":"abstract_parenthesized_declarator","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_abstract_declarator","named":true},{"type":"ms_call_modifier","named":true}]}},"abstract_pointer_declarator":{"type":"abstract_pointer_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"ms_pointer_modifier","named":true},{"type":"type_qualifier","named":true}]}},"alignas_qualifier":{"type":"alignas_qualifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"type_descriptor","named":true}]}},"alignof_expression":{"type":"alignof_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]}}},"argument_list":{"type":"argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"compound_statement","named":true},{"type":"expression","named":true},{"type":"preproc_defined","named":true}]}},"array_declarator":{"type":"array_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true}]},"size":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"type_qualifier","named":true}]}},"assignment_expression":{"type":"assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"call_expression","named":true},{"type":"field_expression","named":true},{"type":"identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"pointer_expression","named":true},{"type":"subscript_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"attribute":{"type":"attribute","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"prefix":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]}},"attribute_declaration":{"type":"attribute_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute","named":true}]}},"attribute_specifier":{"type":"attribute_specifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]}},"attributed_declarator":{"type":"attributed_declarator","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true},{"type":"attribute_declaration","named":true}]}},"attributed_statement":{"type":"attributed_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute_declaration","named":true},{"type":"statement","named":true}]}},"binary_expression":{"type":"binary_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"preproc_defined","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"preproc_defined","named":true}]}}},"bitfield_clause":{"type":"bitfield_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"break_statement":{"type":"break_statement","named":true,"fields":{}},"call_expression":{"type":"call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"case_statement":{"type":"case_statement","named":true,"fields":{"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attributed_statement","named":true},{"type":"break_statement","named":true},{"type":"compound_statement","named":true},{"type":"continue_statement","named":true},{"type":"declaration","named":true},{"type":"do_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_statement","named":true},{"type":"goto_statement","named":true},{"type":"if_statement","named":true},{"type":"labeled_statement","named":true},{"type":"return_statement","named":true},{"type":"seh_leave_statement","named":true},{"type":"seh_try_statement","named":true},{"type":"switch_statement","named":true},{"type":"type_definition","named":true},{"type":"while_statement","named":true}]}},"cast_expression":{"type":"cast_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"char_literal":{"type":"char_literal","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"character","named":true},{"type":"escape_sequence","named":true}]}},"comma_expression":{"type":"comma_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}}},"compound_literal_expression":{"type":"compound_literal_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"initializer_list","named":true}]}}},"compound_statement":{"type":"compound_statement","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true}]}},"concatenated_string":{"type":"concatenated_string","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"string_literal","named":true}]}},"conditional_expression":{"type":"conditional_expression","named":true,"fields":{"alternative":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"consequence":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}}},"continue_statement":{"type":"continue_statement","named":true,"fields":{}},"declaration":{"type":"declaration","named":true,"fields":{"declarator":{"multiple":true,"required":true,"types":[{"type":"array_declarator","named":true},{"type":"attributed_declarator","named":true},{"type":"function_declarator","named":true},{"type":"gnu_asm_expression","named":true},{"type":"identifier","named":true},{"type":"init_declarator","named":true},{"type":"ms_call_modifier","named":true},{"type":"parenthesized_declarator","named":true},{"type":"pointer_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"declaration_list":{"type":"declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true}]}},"do_statement":{"type":"do_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"else_clause":{"type":"else_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}},"enum_specifier":{"type":"enum_specifier","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"enumerator_list","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"type_identifier","named":true}]},"underlying_type":{"multiple":false,"required":false,"types":[{"type":"primitive_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"attribute_specifier","named":true}]}},"enumerator":{"type":"enumerator","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"enumerator_list":{"type":"enumerator_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"enumerator","named":true},{"type":"preproc_call","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true}]}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}},"extension_expression":{"type":"extension_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"field_declaration":{"type":"field_declaration","named":true,"fields":{"declarator":{"multiple":true,"required":false,"types":[{"type":"_field_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"bitfield_clause","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"field_declaration_list":{"type":"field_declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"field_declaration","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true}]}},"field_designator":{"type":"field_designator","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true}]}},"field_expression":{"type":"field_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"field":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"for_statement":{"type":"for_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]},"initializer":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"declaration","named":true},{"type":"expression","named":true}]},"update":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}}},"function_declarator":{"type":"function_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameter_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_specifier","named":true},{"type":"call_expression","named":true},{"type":"gnu_asm_expression","named":true},{"type":"identifier","named":true}]}},"function_definition":{"type":"function_definition","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"declaration","named":true},{"type":"ms_call_modifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"generic_expression":{"type":"generic_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"type_descriptor","named":true}]}},"gnu_asm_clobber_list":{"type":"gnu_asm_clobber_list","named":true,"fields":{"register":{"multiple":true,"required":false,"types":[{"type":"concatenated_string","named":true},{"type":"string_literal","named":true}]}}},"gnu_asm_expression":{"type":"gnu_asm_expression","named":true,"fields":{"assembly_code":{"multiple":false,"required":true,"types":[{"type":"concatenated_string","named":true},{"type":"string_literal","named":true}]},"clobbers":{"multiple":false,"required":false,"types":[{"type":"gnu_asm_clobber_list","named":true}]},"goto_labels":{"multiple":false,"required":false,"types":[{"type":"gnu_asm_goto_list","named":true}]},"input_operands":{"multiple":false,"required":false,"types":[{"type":"gnu_asm_input_operand_list","named":true}]},"output_operands":{"multiple":false,"required":false,"types":[{"type":"gnu_asm_output_operand_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"gnu_asm_qualifier","named":true}]}},"gnu_asm_goto_list":{"type":"gnu_asm_goto_list","named":true,"fields":{"label":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]}}},"gnu_asm_input_operand":{"type":"gnu_asm_input_operand","named":true,"fields":{"constraint":{"multiple":false,"required":true,"types":[{"type":"string_literal","named":true}]},"symbol":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"gnu_asm_input_operand_list":{"type":"gnu_asm_input_operand_list","named":true,"fields":{"operand":{"multiple":true,"required":false,"types":[{"type":"gnu_asm_input_operand","named":true}]}}},"gnu_asm_output_operand":{"type":"gnu_asm_output_operand","named":true,"fields":{"constraint":{"multiple":false,"required":true,"types":[{"type":"string_literal","named":true}]},"symbol":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}}},"gnu_asm_output_operand_list":{"type":"gnu_asm_output_operand_list","named":true,"fields":{"operand":{"multiple":true,"required":false,"types":[{"type":"gnu_asm_output_operand","named":true}]}}},"gnu_asm_qualifier":{"type":"gnu_asm_qualifier","named":true,"fields":{}},"goto_statement":{"type":"goto_statement","named":true,"fields":{"label":{"multiple":false,"required":true,"types":[{"type":"statement_identifier","named":true}]}}},"if_statement":{"type":"if_statement","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else_clause","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}}},"init_declarator":{"type":"init_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true}]}}},"initializer_list":{"type":"initializer_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true},{"type":"initializer_pair","named":true}]}},"initializer_pair":{"type":"initializer_pair","named":true,"fields":{"designator":{"multiple":true,"required":true,"types":[{"type":"field_designator","named":true},{"type":"field_identifier","named":true},{"type":"subscript_designator","named":true},{"type":"subscript_range_designator","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"initializer_list","named":true}]}}},"labeled_statement":{"type":"labeled_statement","named":true,"fields":{"label":{"multiple":false,"required":true,"types":[{"type":"statement_identifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"declaration","named":true},{"type":"statement","named":true}]}},"linkage_specification":{"type":"linkage_specification","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"declaration","named":true},{"type":"declaration_list","named":true},{"type":"function_definition","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"string_literal","named":true}]}}},"macro_type_specifier":{"type":"macro_type_specifier","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]}}},"ms_based_modifier":{"type":"ms_based_modifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]}},"ms_call_modifier":{"type":"ms_call_modifier","named":true,"fields":{}},"ms_declspec_modifier":{"type":"ms_declspec_modifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"ms_pointer_modifier":{"type":"ms_pointer_modifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"ms_restrict_modifier","named":true},{"type":"ms_signed_ptr_modifier","named":true},{"type":"ms_unaligned_ptr_modifier","named":true},{"type":"ms_unsigned_ptr_modifier","named":true}]}},"ms_unaligned_ptr_modifier":{"type":"ms_unaligned_ptr_modifier","named":true,"fields":{}},"null":{"type":"null","named":true,"fields":{}},"offsetof_expression":{"type":"offsetof_expression","named":true,"fields":{"member":{"multiple":false,"required":true,"types":[{"type":"field_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_descriptor","named":true}]}}},"parameter_declaration":{"type":"parameter_declaration","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true},{"type":"_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_declaration","named":true},{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true},{"type":"storage_class_specifier","named":true},{"type":"type_qualifier","named":true}]}},"parameter_list":{"type":"parameter_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"compound_statement","named":true},{"type":"identifier","named":true},{"type":"parameter_declaration","named":true},{"type":"variadic_parameter","named":true}]}},"parenthesized_declarator":{"type":"parenthesized_declarator","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true},{"type":"ms_call_modifier","named":true}]}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"comma_expression","named":true},{"type":"compound_statement","named":true},{"type":"expression","named":true},{"type":"preproc_defined","named":true}]}},"pointer_declarator":{"type":"pointer_declarator","named":true,"fields":{"declarator":{"multiple":false,"required":true,"types":[{"type":"_declarator","named":true},{"type":"_field_declarator","named":true},{"type":"_type_declarator","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"ms_based_modifier","named":true},{"type":"ms_pointer_modifier","named":true},{"type":"type_qualifier","named":true}]}},"pointer_expression":{"type":"pointer_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"preproc_call":{"type":"preproc_call","named":true,"fields":{"argument":{"multiple":false,"required":false,"types":[{"type":"preproc_arg","named":true}]},"directive":{"multiple":false,"required":true,"types":[{"type":"preproc_directive","named":true}]}}},"preproc_def":{"type":"preproc_def","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"preproc_arg","named":true}]}}},"preproc_defined":{"type":"preproc_defined","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"preproc_elif":{"type":"preproc_elif","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_elifdef","named":true},{"type":"preproc_else","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"call_expression","named":true},{"type":"char_literal","named":true},{"type":"identifier","named":true},{"type":"number_literal","named":true},{"type":"parenthesized_expression","named":true},{"type":"preproc_defined","named":true},{"type":"unary_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true}]}},"preproc_elifdef":{"type":"preproc_elifdef","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_elifdef","named":true},{"type":"preproc_else","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true}]}},"preproc_else":{"type":"preproc_else","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true}]}},"preproc_function_def":{"type":"preproc_function_def","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"preproc_params","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"preproc_arg","named":true}]}}},"preproc_if":{"type":"preproc_if","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_elifdef","named":true},{"type":"preproc_else","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"binary_expression","named":true},{"type":"call_expression","named":true},{"type":"char_literal","named":true},{"type":"identifier","named":true},{"type":"number_literal","named":true},{"type":"parenthesized_expression","named":true},{"type":"preproc_defined","named":true},{"type":"unary_expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true}]}},"preproc_ifdef":{"type":"preproc_ifdef","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"preproc_elif","named":true},{"type":"preproc_elifdef","named":true},{"type":"preproc_else","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"declaration","named":true},{"type":"enumerator","named":true},{"type":"field_declaration","named":true},{"type":"function_definition","named":true},{"type":"linkage_specification","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"statement","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true}]}},"preproc_include":{"type":"preproc_include","named":true,"fields":{"path":{"multiple":false,"required":true,"types":[{"type":"call_expression","named":true},{"type":"identifier","named":true},{"type":"string_literal","named":true},{"type":"system_lib_string","named":true}]}}},"preproc_params":{"type":"preproc_params","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]}},"return_statement":{"type":"return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"comma_expression","named":true},{"type":"expression","named":true}]}},"seh_except_clause":{"type":"seh_except_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"filter":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"seh_finally_clause":{"type":"seh_finally_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]}}},"seh_leave_statement":{"type":"seh_leave_statement","named":true,"fields":{}},"seh_try_statement":{"type":"seh_try_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"seh_except_clause","named":true},{"type":"seh_finally_clause","named":true}]}},"sized_type_specifier":{"type":"sized_type_specifier","named":true,"fields":{"type":{"multiple":false,"required":false,"types":[{"type":"primitive_type","named":true},{"type":"type_identifier","named":true}]}}},"sizeof_expression":{"type":"sizeof_expression","named":true,"fields":{"type":{"multiple":false,"required":false,"types":[{"type":"type_descriptor","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"storage_class_specifier":{"type":"storage_class_specifier","named":true,"fields":{}},"string_literal":{"type":"string_literal","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"string_content","named":true}]}},"struct_specifier":{"type":"struct_specifier","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"field_declaration_list","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"type_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true}]}},"subscript_designator":{"type":"subscript_designator","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"subscript_expression":{"type":"subscript_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"index":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"subscript_range_designator":{"type":"subscript_range_designator","named":true,"fields":{"end":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"start":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"switch_statement":{"type":"switch_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"translation_unit":{"type":"translation_unit","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"attributed_statement","named":true},{"type":"break_statement","named":true},{"type":"case_statement","named":true},{"type":"compound_statement","named":true},{"type":"continue_statement","named":true},{"type":"declaration","named":true},{"type":"do_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_statement","named":true},{"type":"function_definition","named":true},{"type":"goto_statement","named":true},{"type":"if_statement","named":true},{"type":"labeled_statement","named":true},{"type":"linkage_specification","named":true},{"type":"preproc_call","named":true},{"type":"preproc_def","named":true},{"type":"preproc_function_def","named":true},{"type":"preproc_if","named":true},{"type":"preproc_ifdef","named":true},{"type":"preproc_include","named":true},{"type":"return_statement","named":true},{"type":"switch_statement","named":true},{"type":"type_definition","named":true},{"type":"type_specifier","named":true},{"type":"while_statement","named":true}]}},"type_definition":{"type":"type_definition","named":true,"fields":{"declarator":{"multiple":true,"required":true,"types":[{"type":"_type_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_specifier","named":true},{"type":"type_qualifier","named":true}]}},"type_descriptor":{"type":"type_descriptor","named":true,"fields":{"declarator":{"multiple":false,"required":false,"types":[{"type":"_abstract_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_specifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"type_qualifier","named":true}]}},"type_qualifier":{"type":"type_qualifier","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"alignas_qualifier","named":true}]}},"unary_expression":{"type":"unary_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"preproc_defined","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"union_specifier":{"type":"union_specifier","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"field_declaration_list","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"type_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"attribute_specifier","named":true},{"type":"ms_declspec_modifier","named":true}]}},"update_expression":{"type":"update_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"variadic_parameter":{"type":"variadic_parameter","named":true,"fields":{}},"while_statement":{"type":"while_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"character":{"type":"character","named":true},"comment":{"type":"comment","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"false":{"type":"false","named":true},"field_identifier":{"type":"field_identifier","named":true},"identifier":{"type":"identifier","named":true},"ms_restrict_modifier":{"type":"ms_restrict_modifier","named":true},"ms_signed_ptr_modifier":{"type":"ms_signed_ptr_modifier","named":true},"ms_unsigned_ptr_modifier":{"type":"ms_unsigned_ptr_modifier","named":true},"number_literal":{"type":"number_literal","named":true},"preproc_arg":{"type":"preproc_arg","named":true},"preproc_directive":{"type":"preproc_directive","named":true},"primitive_type":{"type":"primitive_type","named":true},"statement_identifier":{"type":"statement_identifier","named":true},"string_content":{"type":"string_content","named":true},"system_lib_string":{"type":"system_lib_string","named":true},"true":{"type":"true","named":true},"type_identifier":{"type":"type_identifier","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = cTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "break_statement"
  | "continue_statement"
  | "gnu_asm_qualifier"
  | "ms_call_modifier"
  | "ms_unaligned_ptr_modifier"
  | "null"
  | "seh_leave_statement"
  | "storage_class_specifier"
  | "variadic_parameter"
  | "character"
  | "comment"
  | "escape_sequence"
  | "false"
  | "field_identifier"
  | "identifier"
  | "ms_restrict_modifier"
  | "ms_signed_ptr_modifier"
  | "ms_unsigned_ptr_modifier"
  | "number_literal"
  | "preproc_arg"
  | "preproc_directive"
  | "primitive_type"
  | "statement_identifier"
  | "string_content"
  | "system_lib_string"
  | "true"
  | "type_identifier"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `_abstract_declarator`: `abstract_array_declarator`, `abstract_function_declarator`, `abstract_parenthesized_declarator`, `abstract_pointer_declarator` */
  export type AbstractDeclarator =
    | "abstract_array_declarator"
    | "abstract_function_declarator"
    | "abstract_parenthesized_declarator"
    | "abstract_pointer_declarator";
  /** `_declarator`: `array_declarator`, `attributed_declarator`, `function_declarator`, `identifier`, `parenthesized_declarator`, `pointer_declarator` */
  export type Declarator =
    | "array_declarator"
    | "attributed_declarator"
    | "function_declarator"
    | "identifier"
    | "parenthesized_declarator"
    | "pointer_declarator";
  /** `_field_declarator`: `array_declarator`, `attributed_declarator`, `field_identifier`, `function_declarator`, `parenthesized_declarator`, `pointer_declarator` */
  export type FieldDeclarator =
    | "array_declarator"
    | "attributed_declarator"
    | "field_identifier"
    | "function_declarator"
    | "parenthesized_declarator"
    | "pointer_declarator";
  /** `_type_declarator`: `array_declarator`, `attributed_declarator`, `function_declarator`, `parenthesized_declarator`, `pointer_declarator`, `primitive_type`, … */
  export type TypeDeclarator =
    | "array_declarator"
    | "attributed_declarator"
    | "function_declarator"
    | "parenthesized_declarator"
    | "pointer_declarator"
    | "primitive_type"
    | "type_identifier";
  /** `expression`: `alignof_expression`, `assignment_expression`, `binary_expression`, `call_expression`, `cast_expression`, `char_literal`, … */
  export type Expression =
    | "alignof_expression"
    | "assignment_expression"
    | "binary_expression"
    | "call_expression"
    | "cast_expression"
    | "char_literal"
    | "compound_literal_expression"
    | "concatenated_string"
    | "conditional_expression"
    | "extension_expression"
    | "false"
    | "field_expression"
    | "generic_expression"
    | "gnu_asm_expression"
    | "identifier"
    | "null"
    | "number_literal"
    | "offsetof_expression"
    | "parenthesized_expression"
    | "pointer_expression"
    | "sizeof_expression"
    | "string_literal"
    | "subscript_expression"
    | "true"
    | "unary_expression"
    | "update_expression";
  /** `statement`: `attributed_statement`, `break_statement`, `case_statement`, `compound_statement`, `continue_statement`, `do_statement`, … */
  export type Statement =
    | "attributed_statement"
    | "break_statement"
    | "case_statement"
    | "compound_statement"
    | "continue_statement"
    | "do_statement"
    | "expression_statement"
    | "for_statement"
    | "goto_statement"
    | "if_statement"
    | "labeled_statement"
    | "return_statement"
    | "seh_leave_statement"
    | "seh_try_statement"
    | "switch_statement"
    | "while_statement";
  /** `type_specifier`: `enum_specifier`, `macro_type_specifier`, `primitive_type`, `sized_type_specifier`, `struct_specifier`, `type_identifier`, … */
  export type TypeSpecifier =
    | "enum_specifier"
    | "macro_type_specifier"
    | "primitive_type"
    | "sized_type_specifier"
    | "struct_specifier"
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
   * [‹declarator›] ‹parameters›
   * ```
   */
  export interface AbstractFunctionDeclarator {
    /** `_abstract_declarator` */
    declarator?: Child<Kind.AbstractDeclarator>;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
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
   * ( [(expression | compound_statement) [, (expression | compound_statement)…]] )
   * ```
   */
  export interface ArgumentList {
    /** The children, in order. Each is one of `compound_statement`, `expression`, `preproc_defined` */
    children?: (
      | Child<"compound_statement" | Kind.Expression | "preproc_defined">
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
    /** One of `call_expression`, `field_expression`, `identifier`, `parenthesized_expression`, `comma_expression`, `compound_statement`, … */
    left:
      | Child<
          | "call_expression"
          | "field_expression"
          | "identifier"
          | "parenthesized_expression"
          | "comma_expression"
          | "compound_statement"
          | Kind.Expression
          | "preproc_defined"
          | "pointer_expression"
          | "subscript_expression"
        >
      | Leaf
      | string;
    /** `%=`, `&=`, `*=`, `+=`, `-=`, `/=`, … */
    operator: "%=" | "&=" | "*=" | "+=" | "-=" | "/=" | "<<=" | "=" | ">>=" | "^=" | "|=";
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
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
      | "=="
      | ">"
      | ">="
      | ">>"
      | "^"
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
    /** `expression` */
    function: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.caseStatement()`: a `case_statement`.
   *
   * ```text
   * (case ‹value› | default) : [((attributed_statement | labeled_statement | compound_statement | expression_statement | if_statement | switch_…
   * ```
   */
  export interface CaseStatement {
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `attributed_statement`, `break_statement`, `compound_statement`, `continue_statement`, `declaration`, `do_statement`, … */
    children?: (
      | Child<
          | "attributed_statement"
          | "break_statement"
          | "compound_statement"
          | "continue_statement"
          | "declaration"
          | "do_statement"
          | "expression_statement"
          | "for_statement"
          | "goto_statement"
          | "if_statement"
          | "labeled_statement"
          | "return_statement"
          | "seh_leave_statement"
          | "seh_try_statement"
          | "switch_statement"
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
   * ( ‹type› ) ‹value›
   * ```
   */
  export interface CompoundLiteralExpression {
    /** `type_descriptor` */
    type: Child<"type_descriptor">;
    /** `initializer_list`. Leave it out for an empty `initializer_list`. */
    value?: Child<"initializer_list">;
  }
  /**
   * The input of `b.compoundStatement()`: a `compound_statement`.
   *
   * ```text
   * { [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_specifier ; | pre…
   * ```
   */
  export interface CompoundStatement {
    /** The children, in order. Each is one of `declaration`, `function_definition`, `linkage_specification`, `preproc_call`, `preproc_def`, `preproc_function_def`, … */
    children?: (
      | Child<
          | "declaration"
          | "function_definition"
          | "linkage_specification"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "type_definition"
          | Kind.TypeSpecifier
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.concatenatedString()`: a `concatenated_string`.
   *
   * ```text
   * (identifier string_literal | string_literal string_literal | string_literal identifier) [(string_literal | identifier)…]
   * ```
   */
  export interface ConcatenatedString {
    /** The children, in order. Each is one of `identifier`, `string_literal` */
    children: (Child<"identifier" | "string_literal"> | Leaf | string)[];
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
   * The input of `b.declaration()`: a `declaration`.
   *
   * ```text
   * [(storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier)…] ‹type› [(storage_class_s…
   * ```
   */
  export interface Declaration {
    /** One of `array_declarator`, `attributed_declarator`, `function_declarator`, `gnu_asm_expression`, `identifier`, `init_declarator`, … */
    declarator: Many<
      | Child<
          | "array_declarator"
          | "attributed_declarator"
          | "function_declarator"
          | "gnu_asm_expression"
          | "identifier"
          | "init_declarator"
          | "ms_call_modifier"
          | "parenthesized_declarator"
          | Kind.Declarator
          | Kind.FieldDeclarator
          | Kind.TypeDeclarator
          | "pointer_declarator"
        >
      | Leaf
      | string
    >;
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
  }
  /**
   * The input of `b.declarationList()`: a `declaration_list`.
   *
   * ```text
   * { [(function_definition | linkage_specification | declaration | statement | attributed_statement | type_definition | type_specifier ; | pre…
   * ```
   */
  export interface DeclarationList {
    /** The children, in order. Each is one of `declaration`, `function_definition`, `linkage_specification`, `preproc_call`, `preproc_def`, `preproc_function_def`, … */
    children?: (
      | Child<
          | "declaration"
          | "function_definition"
          | "linkage_specification"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "type_definition"
          | Kind.TypeSpecifier
        >
      | Leaf
      | string
    )[];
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
   * enum (‹name› [: ‹underlyingType›] [‹body›] | ‹body›) [attribute_specifier]
   * ```
   */
  export interface EnumSpecifier {
    /** `enumerator_list`. Leave it out for an empty `enumerator_list`. */
    body?: Child<"enumerator_list">;
    /** `type_identifier` */
    name?: Child<"type_identifier"> | Leaf | string;
    /** `primitive_type` */
    underlyingType?: Child<"primitive_type"> | Leaf | string;
    /** The children, in order. Each is `attribute_specifier` */
    children?: Child<"attribute_specifier">[];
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
   * [(storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier)…] ‹type› [(storage_class_s…
   * ```
   */
  export interface FieldDeclaration {
    /** `_field_declarator` */
    declarator?: Many<Child<Kind.FieldDeclarator> | Leaf | string>;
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
  }
  /**
   * The input of `b.fieldDeclarationList()`: a `field_declaration_list`.
   *
   * ```text
   * { [(field_declaration | preproc_def | preproc_function_def | preproc_call | preproc_if | preproc_ifdef)…] }
   * ```
   */
  export interface FieldDeclarationList {
    /** The children, in order. Each is one of `field_declaration`, `preproc_call`, `preproc_def`, `preproc_function_def`, `preproc_if`, `preproc_ifdef` */
    children?: Child<
      | "field_declaration"
      | "preproc_call"
      | "preproc_def"
      | "preproc_function_def"
      | "preproc_if"
      | "preproc_ifdef"
    >[];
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
    /** `field_identifier` */
    field: Child<"field_identifier"> | Leaf | string;
    /** `->`, `.` */
    operator: "->" | ".";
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
   * The input of `b.functionDeclarator()`: a `function_declarator`.
   *
   * ```text
   * ‹declarator› ‹parameters› [gnu_asm_expression] [(attribute_specifier | identifier | call_expression)…]
   * ```
   */
  export interface FunctionDeclarator {
    /** One of `_declarator`, `_field_declarator`, `_type_declarator` */
    declarator: Child<Kind.Declarator | Kind.FieldDeclarator | Kind.TypeDeclarator> | Leaf | string;
    /** `parameter_list`. Leave it out for an empty `parameter_list`. */
    parameters?: Child<"parameter_list">;
    /** The children, in order. Each is one of `attribute_specifier`, `call_expression`, `gnu_asm_expression`, `identifier` */
    children?: (
      | Child<"attribute_specifier" | "call_expression" | "gnu_asm_expression" | "identifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.functionDefinition()`: a `function_definition`.
   *
   * ```text
   * [ms_call_modifier] [(storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier)…] ‹type…
   * ```
   */
  export interface FunctionDefinition {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** `_declarator` */
    declarator: Child<Kind.Declarator> | Leaf | string;
    /** `type_specifier` */
    type: Child<Kind.TypeSpecifier> | Leaf | string;
    /** The children, in order. Each is one of `attribute_declaration`, `attribute_specifier`, `declaration`, `ms_call_modifier`, `ms_declspec_modifier`, `storage_class_specifier`, … */
    children?: (
      | Child<
          | "attribute_declaration"
          | "attribute_specifier"
          | "declaration"
          | "ms_call_modifier"
          | "ms_declspec_modifier"
          | "storage_class_specifier"
          | "type_qualifier"
        >
      | Leaf
      | string
    )[];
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
    /** One of `concatenated_string`, `string_literal` */
    register?: Many<Child<"concatenated_string" | "string_literal">>;
  }
  /**
   * The input of `b.gnuAsmExpression()`: a `gnu_asm_expression`.
   *
   * ```text
   * (asm | __asm__ | __asm) [gnu_asm_qualifier…] ( ‹assemblyCode› [‹outputOperands› [‹inputOperands› [‹clobbers› [‹gotoLabels›]]]] )
   * ```
   */
  export interface GnuAsmExpression {
    /** One of `concatenated_string`, `string_literal` */
    assemblyCode: Child<"concatenated_string" | "string_literal">;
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
   * if ‹condition› ‹consequence› [‹alternative›]
   * ```
   */
  export interface IfStatement {
    /** `else_clause` */
    alternative?: Child<"else_clause">;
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
    /** `statement` */
    consequence: Child<Kind.Statement> | Leaf | string;
  }
  /**
   * The input of `b.initDeclarator()`: a `init_declarator`.
   *
   * ```text
   * ‹declarator› = ‹value›
   * ```
   */
  export interface InitDeclarator {
    /** `_declarator` */
    declarator: Child<Kind.Declarator> | Leaf | string;
    /** One of `expression`, `initializer_list`. Leave it out for an empty `initializer_list`. */
    value?: Child<Kind.Expression | "initializer_list"> | Leaf | string;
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
   * The input of `b.macroTypeSpecifier()`: a `macro_type_specifier`.
   *
   * ```text
   * ‹name› ( ‹type› )
   * ```
   */
  export interface MacroTypeSpecifier {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `type_descriptor` */
    type: Child<"type_descriptor">;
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
   * The input of `b.parameterDeclaration()`: a `parameter_declaration`.
   *
   * ```text
   * [(storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier)…] ‹type› [(storage_class_s…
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
  }
  /**
   * The input of `b.parameterList()`: a `parameter_list`.
   *
   * ```text
   * ( ([(parameter_declaration | variadic_parameter) [, (parameter_declaration | variadic_parameter)…]] | compound_statement) )
   * ```
   */
  export interface ParameterList {
    /** The children, in order. Each is one of `compound_statement`, `identifier`, `parameter_declaration`, `variadic_parameter` */
    children?: (
      | Child<"compound_statement" | "identifier" | "parameter_declaration" | "variadic_parameter">
      | Leaf
      | string
    )[];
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
   * ( (expression | comma_expression | compound_statement) )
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
    /** The children, in order. Each is one of `declaration`, `enumerator`, `field_declaration`, `function_definition`, `linkage_specification`, `preproc_call`, … */
    children?: (
      | Child<
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "function_definition"
          | "linkage_specification"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "type_definition"
          | Kind.TypeSpecifier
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
    /** The children, in order. Each is one of `declaration`, `enumerator`, `field_declaration`, `function_definition`, `linkage_specification`, `preproc_call`, … */
    children?: (
      | Child<
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "function_definition"
          | "linkage_specification"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "type_definition"
          | Kind.TypeSpecifier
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
    /** The children, in order. Each is one of `declaration`, `enumerator`, `field_declaration`, `function_definition`, `linkage_specification`, `preproc_call`, … */
    children?: (
      | Child<
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "function_definition"
          | "linkage_specification"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "type_definition"
          | Kind.TypeSpecifier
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
    /** The children, in order. Each is one of `declaration`, `enumerator`, `field_declaration`, `function_definition`, `linkage_specification`, `preproc_call`, … */
    children?: (
      | Child<
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "function_definition"
          | "linkage_specification"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "type_definition"
          | Kind.TypeSpecifier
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
    /** The children, in order. Each is one of `declaration`, `enumerator`, `field_declaration`, `function_definition`, `linkage_specification`, `preproc_call`, … */
    children?: (
      | Child<
          | "declaration"
          | "enumerator"
          | "field_declaration"
          | "function_definition"
          | "linkage_specification"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | Kind.Statement
          | "type_definition"
          | Kind.TypeSpecifier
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
   * The input of `b.returnStatement()`: a `return_statement`.
   *
   * ```text
   * return [expression | comma_expression] ;
   * ```
   */
  export interface ReturnStatement {
    /** The children, in order. Each is one of `comma_expression`, `expression` */
    children?: (Child<"comma_expression" | Kind.Expression> | Leaf | string)[];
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
   * sizeof (‹value› | ( ‹type› ))
   * ```
   */
  export interface SizeofExpression {
    /** `type_descriptor` */
    type?: Child<"type_descriptor">;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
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
   * struct [attribute_specifier] [ms_declspec_modifier] (‹name› [‹body›] | ‹body›) [attribute_specifier]
   * ```
   */
  export interface StructSpecifier {
    /** `field_declaration_list`. Leave it out for an empty `field_declaration_list`. */
    body?: Child<"field_declaration_list">;
    /** `type_identifier` */
    name?: Child<"type_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `attribute_specifier`, `ms_declspec_modifier` */
    children?: Child<"attribute_specifier" | "ms_declspec_modifier">[];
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
   * ‹argument› [ ‹index› ]
   * ```
   */
  export interface SubscriptExpression {
    /** `expression` */
    argument: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    index: Child<Kind.Expression> | Leaf | string;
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
   * The input of `b.translationUnit()`: a `translation_unit`.
   *
   * ```text
   * [(function_definition | linkage_specification | declaration | (case_statement | attributed_statement | labeled_statement | compound_stateme…
   * ```
   */
  export interface TranslationUnit {
    /** The children, in order. Each is one of `attributed_statement`, `break_statement`, `case_statement`, `compound_statement`, `continue_statement`, `declaration`, … */
    children?: (
      | Child<
          | "attributed_statement"
          | "break_statement"
          | "case_statement"
          | "compound_statement"
          | "continue_statement"
          | "declaration"
          | "do_statement"
          | "expression_statement"
          | "for_statement"
          | "function_definition"
          | "goto_statement"
          | "if_statement"
          | "labeled_statement"
          | "linkage_specification"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
          | "preproc_include"
          | "return_statement"
          | "switch_statement"
          | "type_definition"
          | Kind.TypeSpecifier
          | "while_statement"
        >
      | Leaf
      | string
    )[];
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
   * The input of `b.typeQualifier()`: a `type_qualifier`.
   *
   * ```text
   * (const | constexpr | volatile | restrict | __restrict__ | __extension__ | _Atomic | _Noreturn | noreturn | _Nonnull | alignas_qualifier)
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
    /** Prints the `constexpr` keyword. */
    constexpr?: boolean;
    /** Prints the `noreturn` keyword. */
    noreturn?: boolean;
    /** Prints the `restrict` keyword. */
    restrict?: boolean;
    /** Prints the `volatile` keyword. */
    volatile?: boolean;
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
    /** `!`, `+`, `-`, `~` */
    operator: "!" | "+" | "-" | "~";
  }
  /**
   * The input of `b.unionSpecifier()`: a `union_specifier`.
   *
   * ```text
   * union [ms_declspec_modifier] (‹name› [‹body›] | ‹body›) [attribute_specifier]
   * ```
   */
  export interface UnionSpecifier {
    /** `field_declaration_list`. Leave it out for an empty `field_declaration_list`. */
    body?: Child<"field_declaration_list">;
    /** `type_identifier` */
    name?: Child<"type_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `attribute_specifier`, `ms_declspec_modifier` */
    children?: Child<"attribute_specifier" | "ms_declspec_modifier">[];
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
   * The input of `b.whileStatement()`: a `while_statement`.
   *
   * ```text
   * while ‹condition› ‹body›
   * ```
   */
  export interface WhileStatement {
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
   * [‹declarator›] ‹parameters›
   * ```
   *
   * Optional: `declarator`, `parameters`.
   */
  abstractFunctionDeclarator(
    input?: Input.AbstractFunctionDeclarator,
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
   * ( [(expression | compound_statement) [, (expression | compound_statement)…]] )
   * ```
   *
   * Optional: `children`.
   */
  argumentList(
    input?:
      | Input.ArgumentList
      | (Child<"compound_statement" | Kind.Expression | "preproc_defined"> | Leaf | string)[],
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
   * Required: `left`, `operator`, `right`.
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
   * (case ‹value› | default) : [((attributed_statement | labeled_statement | compound_statement | expression_statement | if_statement | switch_…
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
              | "compound_statement"
              | "continue_statement"
              | "declaration"
              | "do_statement"
              | "expression_statement"
              | "for_statement"
              | "goto_statement"
              | "if_statement"
              | "labeled_statement"
              | "return_statement"
              | "seh_leave_statement"
              | "seh_try_statement"
              | "switch_statement"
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
   * ( ‹type› ) ‹value›
   * ```
   *
   * Required: `type`.
   * Optional: `value`.
   */
  compoundLiteralExpression(
    input: Input.CompoundLiteralExpression,
  ): Built<"compound_literal_expression">;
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
              | "declaration"
              | "function_definition"
              | "linkage_specification"
              | "preproc_call"
              | "preproc_def"
              | "preproc_function_def"
              | "preproc_if"
              | "preproc_ifdef"
              | "preproc_include"
              | Kind.Statement
              | "type_definition"
              | Kind.TypeSpecifier
            >
          | Leaf
          | string
        )[],
  ): Built<"compound_statement">;
  /**
   * Builds a `concatenated_string`.
   *
   * ```text
   * (identifier string_literal | string_literal string_literal | string_literal identifier) [(string_literal | identifier)…]
   * ```
   *
   * Required: `children`.
   */
  concatenatedString(
    input: Input.ConcatenatedString | (Child<"identifier" | "string_literal"> | Leaf | string)[],
  ): Built<"concatenated_string">;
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
   * [(storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier)…] ‹type› [(storage_class_s…
   * ```
   *
   * Required: `declarator`, `type`.
   * Optional: `children`.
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
              | "declaration"
              | "function_definition"
              | "linkage_specification"
              | "preproc_call"
              | "preproc_def"
              | "preproc_function_def"
              | "preproc_if"
              | "preproc_ifdef"
              | "preproc_include"
              | Kind.Statement
              | "type_definition"
              | Kind.TypeSpecifier
            >
          | Leaf
          | string
        )[],
  ): Built<"declaration_list">;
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
   * enum (‹name› [: ‹underlyingType›] [‹body›] | ‹body›) [attribute_specifier]
   * ```
   *
   * Optional: `body`, `name`, `underlyingType`, `children`.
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
   * [(storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier)…] ‹type› [(storage_class_s…
   * ```
   *
   * Required: `type`.
   * Optional: `declarator`, `children`.
   */
  fieldDeclaration(input: Input.FieldDeclaration): Built<"field_declaration">;
  /**
   * Builds a `field_declaration_list`.
   *
   * ```text
   * { [(field_declaration | preproc_def | preproc_function_def | preproc_call | preproc_if | preproc_ifdef)…] }
   * ```
   *
   * Optional: `children`.
   */
  fieldDeclarationList(
    input?:
      | Input.FieldDeclarationList
      | Child<
          | "field_declaration"
          | "preproc_call"
          | "preproc_def"
          | "preproc_function_def"
          | "preproc_if"
          | "preproc_ifdef"
        >[],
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
   * Builds a `function_declarator`.
   *
   * ```text
   * ‹declarator› ‹parameters› [gnu_asm_expression] [(attribute_specifier | identifier | call_expression)…]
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
   * [ms_call_modifier] [(storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier)…] ‹type…
   * ```
   *
   * Required: `declarator`, `type`.
   * Optional: `body`, `children`.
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
   * if ‹condition› ‹consequence› [‹alternative›]
   * ```
   *
   * Required: `condition`, `consequence`.
   * Optional: `alternative`.
   */
  ifStatement(input: Input.IfStatement): Built<"if_statement">;
  /**
   * Builds a `init_declarator`.
   *
   * ```text
   * ‹declarator› = ‹value›
   * ```
   *
   * Required: `declarator`.
   * Optional: `value`.
   */
  initDeclarator(input: Input.InitDeclarator): Built<"init_declarator">;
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
   * Builds a `macro_type_specifier`.
   *
   * ```text
   * ‹name› ( ‹type› )
   * ```
   *
   * Required: `name`, `type`.
   */
  macroTypeSpecifier(input: Input.MacroTypeSpecifier): Built<"macro_type_specifier">;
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
   * Builds a `parameter_declaration`.
   *
   * ```text
   * [(storage_class_specifier | type_qualifier | attribute_specifier | attribute_declaration | ms_declspec_modifier)…] ‹type› [(storage_class_s…
   * ```
   *
   * Required: `type`.
   * Optional: `declarator`, `children`.
   */
  parameterDeclaration(input: Input.ParameterDeclaration): Built<"parameter_declaration">;
  /**
   * Builds a `parameter_list`.
   *
   * ```text
   * ( ([(parameter_declaration | variadic_parameter) [, (parameter_declaration | variadic_parameter)…]] | compound_statement) )
   * ```
   *
   * Optional: `children`.
   */
  parameterList(
    input?:
      | Input.ParameterList
      | (
          | Child<
              "compound_statement" | "identifier" | "parameter_declaration" | "variadic_parameter"
            >
          | Leaf
          | string
        )[],
  ): Built<"parameter_list">;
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
   * ( (expression | comma_expression | compound_statement) )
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
              | "declaration"
              | "enumerator"
              | "field_declaration"
              | "function_definition"
              | "linkage_specification"
              | "preproc_call"
              | "preproc_def"
              | "preproc_function_def"
              | "preproc_if"
              | "preproc_ifdef"
              | "preproc_include"
              | Kind.Statement
              | "type_definition"
              | Kind.TypeSpecifier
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
   * Builds a `return_statement`.
   *
   * ```text
   * return [expression | comma_expression] ;
   * ```
   *
   * Optional: `children`.
   */
  returnStatement(
    input?: Input.ReturnStatement | (Child<"comma_expression" | Kind.Expression> | Leaf | string)[],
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
   * sizeof (‹value› | ( ‹type› ))
   * ```
   *
   * Optional: `type`, `value`.
   */
  sizeofExpression(input?: Input.SizeofExpression): Built<"sizeof_expression">;
  /**
   * A `storage_class_specifier`, from its text.
   *
   * ```text
   * (extern | static | auto | register | inline | __inline | __inline__ | __forceinline | thread_local | __thread)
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
   * struct [attribute_specifier] [ms_declspec_modifier] (‹name› [‹body›] | ‹body›) [attribute_specifier]
   * ```
   *
   * Optional: `body`, `name`, `children`.
   */
  structSpecifier(
    input?: Input.StructSpecifier | Child<"attribute_specifier" | "ms_declspec_modifier">[],
  ): Built<"struct_specifier">;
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
   * ‹argument› [ ‹index› ]
   * ```
   *
   * Required: `argument`, `index`.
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
   * Builds a `translation_unit`.
   *
   * ```text
   * [(function_definition | linkage_specification | declaration | (case_statement | attributed_statement | labeled_statement | compound_stateme…
   * ```
   *
   * Optional: `children`.
   */
  translationUnit(
    input?:
      | Input.TranslationUnit
      | (
          | Child<
              | "attributed_statement"
              | "break_statement"
              | "case_statement"
              | "compound_statement"
              | "continue_statement"
              | "declaration"
              | "do_statement"
              | "expression_statement"
              | "for_statement"
              | "function_definition"
              | "goto_statement"
              | "if_statement"
              | "labeled_statement"
              | "linkage_specification"
              | "preproc_call"
              | "preproc_def"
              | "preproc_function_def"
              | "preproc_if"
              | "preproc_ifdef"
              | "preproc_include"
              | "return_statement"
              | "switch_statement"
              | "type_definition"
              | Kind.TypeSpecifier
              | "while_statement"
            >
          | Leaf
          | string
        )[],
  ): Built<"translation_unit">;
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
   * Builds a `type_qualifier`.
   *
   * ```text
   * (const | constexpr | volatile | restrict | __restrict__ | __extension__ | _Atomic | _Noreturn | noreturn | _Nonnull | alignas_qualifier)
   * ```
   *
   * Optional: `children`.
   * Keywords: `_Atomic`, `_Nonnull`, `_Noreturn`, `__extension__`, `__restrict__`, `const`, `constexpr`, `noreturn`, `restrict`, `volatile`.
   */
  typeQualifier(
    input?: Input.TypeQualifier | Child<"alignas_qualifier">[],
  ): Built<"type_qualifier">;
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
   * union [ms_declspec_modifier] (‹name› [‹body›] | ‹body›) [attribute_specifier]
   * ```
   *
   * Optional: `body`, `name`, `children`.
   */
  unionSpecifier(
    input?: Input.UnionSpecifier | Child<"attribute_specifier" | "ms_declspec_modifier">[],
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
   * A `variadic_parameter`, from its text.
   *
   * ```text
   * ...
   * ```
   */
  variadicParameter(text?: string): Built<"variadic_parameter">;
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
   * A `number_literal`, from its text.
   *
   * ```text
   * [‹text›] [‹text›] ((‹text›… [' ‹text›……] | ‹text› ‹text›… [' ‹text›……]) [. [‹text›… [' ‹text›……]]] | . ‹text›… [' ‹text›……]) [‹text› [[‹tex…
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
