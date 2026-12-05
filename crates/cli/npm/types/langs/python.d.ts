// Auto-generated from tree-sitter-python
/* eslint-disable */
/* prettier-ignore */
type pythonTypes = {"_compound_statement":{"type":"_compound_statement","named":true,"subtypes":[{"type":"class_definition","named":true},{"type":"decorated_definition","named":true},{"type":"for_statement","named":true},{"type":"function_definition","named":true},{"type":"if_statement","named":true},{"type":"match_statement","named":true},{"type":"try_statement","named":true},{"type":"while_statement","named":true},{"type":"with_statement","named":true}]},"_simple_statement":{"type":"_simple_statement","named":true,"subtypes":[{"type":"assert_statement","named":true},{"type":"break_statement","named":true},{"type":"continue_statement","named":true},{"type":"delete_statement","named":true},{"type":"exec_statement","named":true},{"type":"expression_statement","named":true},{"type":"future_import_statement","named":true},{"type":"global_statement","named":true},{"type":"import_from_statement","named":true},{"type":"import_statement","named":true},{"type":"nonlocal_statement","named":true},{"type":"pass_statement","named":true},{"type":"print_statement","named":true},{"type":"raise_statement","named":true},{"type":"return_statement","named":true},{"type":"type_alias_statement","named":true}]},"expression":{"type":"expression","named":true,"subtypes":[{"type":"as_pattern","named":true},{"type":"boolean_operator","named":true},{"type":"comparison_operator","named":true},{"type":"conditional_expression","named":true},{"type":"lambda","named":true},{"type":"named_expression","named":true},{"type":"not_operator","named":true},{"type":"primary_expression","named":true}]},"parameter":{"type":"parameter","named":true,"subtypes":[{"type":"default_parameter","named":true},{"type":"dictionary_splat_pattern","named":true},{"type":"identifier","named":true},{"type":"keyword_separator","named":true},{"type":"list_splat_pattern","named":true},{"type":"positional_separator","named":true},{"type":"tuple_pattern","named":true},{"type":"typed_default_parameter","named":true},{"type":"typed_parameter","named":true}]},"pattern":{"type":"pattern","named":true,"subtypes":[{"type":"attribute","named":true},{"type":"identifier","named":true},{"type":"list_pattern","named":true},{"type":"list_splat_pattern","named":true},{"type":"subscript","named":true},{"type":"tuple_pattern","named":true}]},"primary_expression":{"type":"primary_expression","named":true,"subtypes":[{"type":"attribute","named":true},{"type":"await","named":true},{"type":"binary_operator","named":true},{"type":"call","named":true},{"type":"concatenated_string","named":true},{"type":"dictionary","named":true},{"type":"dictionary_comprehension","named":true},{"type":"ellipsis","named":true},{"type":"false","named":true},{"type":"float","named":true},{"type":"generator_expression","named":true},{"type":"identifier","named":true},{"type":"integer","named":true},{"type":"list","named":true},{"type":"list_comprehension","named":true},{"type":"list_splat","named":true},{"type":"none","named":true},{"type":"parenthesized_expression","named":true},{"type":"set","named":true},{"type":"set_comprehension","named":true},{"type":"string","named":true},{"type":"subscript","named":true},{"type":"true","named":true},{"type":"tuple","named":true},{"type":"unary_operator","named":true}]},"aliased_import":{"type":"aliased_import","named":true,"fields":{"alias":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"dotted_name","named":true}]}}},"argument_list":{"type":"argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"dictionary_splat","named":true},{"type":"expression","named":true},{"type":"keyword_argument","named":true},{"type":"list_splat","named":true},{"type":"parenthesized_expression","named":true}]}},"as_pattern":{"type":"as_pattern","named":true,"fields":{"alias":{"multiple":false,"required":false,"types":[{"type":"as_pattern_target","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"case_pattern","named":true},{"type":"expression","named":true},{"type":"identifier","named":true}]}},"assert_statement":{"type":"assert_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"assignment":{"type":"assignment","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true},{"type":"pattern_list","named":true}]},"right":{"multiple":false,"required":false,"types":[{"type":"assignment","named":true},{"type":"augmented_assignment","named":true},{"type":"expression","named":true},{"type":"expression_list","named":true},{"type":"pattern_list","named":true},{"type":"yield","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}}},"attribute":{"type":"attribute","named":true,"fields":{"attribute":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]}}},"augmented_assignment":{"type":"augmented_assignment","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true},{"type":"pattern_list","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"assignment","named":true},{"type":"augmented_assignment","named":true},{"type":"expression","named":true},{"type":"expression_list","named":true},{"type":"pattern_list","named":true},{"type":"yield","named":true}]}}},"await":{"type":"await","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]}},"binary_operator":{"type":"binary_operator","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]}}},"block":{"type":"block","named":true,"fields":{"alternative":{"multiple":true,"required":false,"types":[{"type":"case_clause","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"_compound_statement","named":true},{"type":"_simple_statement","named":true}]}},"boolean_operator":{"type":"boolean_operator","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"break_statement":{"type":"break_statement","named":true,"fields":{}},"call":{"type":"call","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true},{"type":"generator_expression","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]}}},"case_clause":{"type":"case_clause","named":true,"fields":{"consequence":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"guard":{"multiple":false,"required":false,"types":[{"type":"if_clause","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"case_pattern","named":true}]}},"case_pattern":{"type":"case_pattern","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"as_pattern","named":true},{"type":"class_pattern","named":true},{"type":"complex_pattern","named":true},{"type":"concatenated_string","named":true},{"type":"dict_pattern","named":true},{"type":"dotted_name","named":true},{"type":"false","named":true},{"type":"float","named":true},{"type":"integer","named":true},{"type":"keyword_pattern","named":true},{"type":"list_pattern","named":true},{"type":"none","named":true},{"type":"splat_pattern","named":true},{"type":"string","named":true},{"type":"true","named":true},{"type":"tuple_pattern","named":true},{"type":"union_pattern","named":true}]}},"chevron":{"type":"chevron","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"class_definition":{"type":"class_definition","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"superclasses":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameter","named":true}]}}},"class_pattern":{"type":"class_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"case_pattern","named":true},{"type":"dotted_name","named":true}]}},"comparison_operator":{"type":"comparison_operator","named":true,"fields":{"operators":{"multiple":true,"required":true,"types":[]}},"children":{"multiple":true,"required":true,"types":[{"type":"primary_expression","named":true}]}},"complex_pattern":{"type":"complex_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"float","named":true},{"type":"integer","named":true}]}},"concatenated_string":{"type":"concatenated_string","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"string","named":true}]}},"conditional_expression":{"type":"conditional_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"constrained_type":{"type":"constrained_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true}]}},"continue_statement":{"type":"continue_statement","named":true,"fields":{}},"decorated_definition":{"type":"decorated_definition","named":true,"fields":{"definition":{"multiple":false,"required":true,"types":[{"type":"class_definition","named":true},{"type":"function_definition","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"decorator","named":true}]}},"decorator":{"type":"decorator","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"default_parameter":{"type":"default_parameter","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"tuple_pattern","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"delete_statement":{"type":"delete_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"expression_list","named":true}]}},"dict_pattern":{"type":"dict_pattern","named":true,"fields":{"key":{"multiple":true,"required":false,"types":[{"type":"class_pattern","named":true},{"type":"complex_pattern","named":true},{"type":"concatenated_string","named":true},{"type":"dict_pattern","named":true},{"type":"dotted_name","named":true},{"type":"false","named":true},{"type":"float","named":true},{"type":"integer","named":true},{"type":"list_pattern","named":true},{"type":"none","named":true},{"type":"splat_pattern","named":true},{"type":"string","named":true},{"type":"true","named":true},{"type":"tuple_pattern","named":true},{"type":"union_pattern","named":true}]},"value":{"multiple":true,"required":false,"types":[{"type":"case_pattern","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"splat_pattern","named":true}]}},"dictionary":{"type":"dictionary","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"dictionary_splat","named":true},{"type":"pair","named":true}]}},"dictionary_comprehension":{"type":"dictionary_comprehension","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"pair","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"for_in_clause","named":true},{"type":"if_clause","named":true}]}},"dictionary_splat":{"type":"dictionary_splat","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"dictionary_splat_pattern":{"type":"dictionary_splat_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"attribute","named":true},{"type":"identifier","named":true},{"type":"subscript","named":true}]}},"dotted_name":{"type":"dotted_name","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]}},"elif_clause":{"type":"elif_clause","named":true,"fields":{"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}}},"else_clause":{"type":"else_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}}},"except_clause":{"type":"except_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"block","named":true},{"type":"expression","named":true}]}},"except_group_clause":{"type":"except_group_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"block","named":true},{"type":"expression","named":true}]}},"exec_statement":{"type":"exec_statement","named":true,"fields":{"code":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"string","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}},"expression_list":{"type":"expression_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"assignment","named":true},{"type":"augmented_assignment","named":true},{"type":"expression","named":true},{"type":"yield","named":true}]}},"finally_clause":{"type":"finally_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"for_in_clause":{"type":"for_in_clause","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true},{"type":"pattern_list","named":true}]},"right":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}}},"for_statement":{"type":"for_statement","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else_clause","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"left":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true},{"type":"pattern_list","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"expression_list","named":true}]}}},"format_expression":{"type":"format_expression","named":true,"fields":{"expression":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"expression_list","named":true},{"type":"pattern_list","named":true},{"type":"yield","named":true}]},"format_specifier":{"multiple":false,"required":false,"types":[{"type":"format_specifier","named":true}]},"type_conversion":{"multiple":false,"required":false,"types":[{"type":"type_conversion","named":true}]}}},"format_specifier":{"type":"format_specifier","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"format_expression","named":true}]}},"function_definition":{"type":"function_definition","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameter","named":true}]}}},"future_import_statement":{"type":"future_import_statement","named":true,"fields":{"name":{"multiple":true,"required":true,"types":[{"type":"aliased_import","named":true},{"type":"dotted_name","named":true}]}}},"generator_expression":{"type":"generator_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"for_in_clause","named":true},{"type":"if_clause","named":true}]}},"generic_type":{"type":"generic_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"type_parameter","named":true}]}},"global_statement":{"type":"global_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]}},"if_clause":{"type":"if_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"if_statement":{"type":"if_statement","named":true,"fields":{"alternative":{"multiple":true,"required":false,"types":[{"type":"elif_clause","named":true},{"type":"else_clause","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}}},"import_from_statement":{"type":"import_from_statement","named":true,"fields":{"module_name":{"multiple":false,"required":true,"types":[{"type":"dotted_name","named":true},{"type":"relative_import","named":true}]},"name":{"multiple":true,"required":false,"types":[{"type":"aliased_import","named":true},{"type":"dotted_name","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"wildcard_import","named":true}]}},"import_prefix":{"type":"import_prefix","named":true,"fields":{}},"import_statement":{"type":"import_statement","named":true,"fields":{"name":{"multiple":true,"required":true,"types":[{"type":"aliased_import","named":true},{"type":"dotted_name","named":true}]}}},"interpolation":{"type":"interpolation","named":true,"fields":{"expression":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"expression_list","named":true},{"type":"pattern_list","named":true},{"type":"yield","named":true}]},"format_specifier":{"multiple":false,"required":false,"types":[{"type":"format_specifier","named":true}]},"type_conversion":{"multiple":false,"required":false,"types":[{"type":"type_conversion","named":true}]}}},"keyword_argument":{"type":"keyword_argument","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"keyword_pattern":{"type":"keyword_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"class_pattern","named":true},{"type":"complex_pattern","named":true},{"type":"concatenated_string","named":true},{"type":"dict_pattern","named":true},{"type":"dotted_name","named":true},{"type":"false","named":true},{"type":"float","named":true},{"type":"identifier","named":true},{"type":"integer","named":true},{"type":"list_pattern","named":true},{"type":"none","named":true},{"type":"splat_pattern","named":true},{"type":"string","named":true},{"type":"true","named":true},{"type":"tuple_pattern","named":true},{"type":"union_pattern","named":true}]}},"keyword_separator":{"type":"keyword_separator","named":true,"fields":{}},"lambda":{"type":"lambda","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"parameters":{"multiple":false,"required":false,"types":[{"type":"lambda_parameters","named":true}]}}},"lambda_parameters":{"type":"lambda_parameters","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"parameter","named":true}]}},"list":{"type":"list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"list_splat","named":true},{"type":"parenthesized_list_splat","named":true},{"type":"yield","named":true}]}},"list_comprehension":{"type":"list_comprehension","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"for_in_clause","named":true},{"type":"if_clause","named":true}]}},"list_pattern":{"type":"list_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"case_pattern","named":true},{"type":"pattern","named":true}]}},"list_splat":{"type":"list_splat","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"attribute","named":true},{"type":"expression","named":true},{"type":"identifier","named":true},{"type":"subscript","named":true}]}},"list_splat_pattern":{"type":"list_splat_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"attribute","named":true},{"type":"identifier","named":true},{"type":"subscript","named":true}]}},"match_statement":{"type":"match_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"subject":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}}},"member_type":{"type":"member_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"type","named":true}]}},"module":{"type":"module","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_compound_statement","named":true},{"type":"_simple_statement","named":true}]}},"named_expression":{"type":"named_expression","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"nonlocal_statement":{"type":"nonlocal_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]}},"not_operator":{"type":"not_operator","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"pair":{"type":"pair","named":true,"fields":{"key":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"parameters":{"type":"parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"parameter","named":true}]}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"list_splat","named":true},{"type":"parenthesized_expression","named":true},{"type":"yield","named":true}]}},"parenthesized_list_splat":{"type":"parenthesized_list_splat","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"list_splat","named":true},{"type":"parenthesized_expression","named":true}]}},"pass_statement":{"type":"pass_statement","named":true,"fields":{}},"pattern_list":{"type":"pattern_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"pattern","named":true}]}},"positional_separator":{"type":"positional_separator","named":true,"fields":{}},"print_statement":{"type":"print_statement","named":true,"fields":{"argument":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"chevron","named":true}]}},"raise_statement":{"type":"raise_statement","named":true,"fields":{"cause":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"expression_list","named":true}]}},"relative_import":{"type":"relative_import","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"dotted_name","named":true},{"type":"import_prefix","named":true}]}},"return_statement":{"type":"return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"expression_list","named":true}]}},"set":{"type":"set","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"list_splat","named":true},{"type":"parenthesized_list_splat","named":true},{"type":"yield","named":true}]}},"set_comprehension":{"type":"set_comprehension","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"for_in_clause","named":true},{"type":"if_clause","named":true}]}},"slice":{"type":"slice","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}},"splat_pattern":{"type":"splat_pattern","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"splat_type":{"type":"splat_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"string":{"type":"string","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"interpolation","named":true},{"type":"string_content","named":true},{"type":"string_end","named":true},{"type":"string_start","named":true}]}},"string_content":{"type":"string_content","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_interpolation","named":true},{"type":"escape_sequence","named":true}]}},"subscript":{"type":"subscript","named":true,"fields":{"subscript":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"slice","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]}}},"try_statement":{"type":"try_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"else_clause","named":true},{"type":"except_clause","named":true},{"type":"except_group_clause","named":true},{"type":"finally_clause","named":true}]}},"tuple":{"type":"tuple","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"list_splat","named":true},{"type":"parenthesized_list_splat","named":true},{"type":"yield","named":true}]}},"tuple_pattern":{"type":"tuple_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"case_pattern","named":true},{"type":"pattern","named":true}]}},"type":{"type":"type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"constrained_type","named":true},{"type":"expression","named":true},{"type":"generic_type","named":true},{"type":"member_type","named":true},{"type":"splat_type","named":true},{"type":"union_type","named":true}]}},"type_alias_statement":{"type":"type_alias_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true}]}},"type_parameter":{"type":"type_parameter","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true}]}},"typed_default_parameter":{"type":"typed_default_parameter","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"typed_parameter":{"type":"typed_parameter","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"dictionary_splat_pattern","named":true},{"type":"identifier","named":true},{"type":"list_splat_pattern","named":true}]}},"unary_operator":{"type":"unary_operator","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"union_pattern":{"type":"union_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"class_pattern","named":true},{"type":"complex_pattern","named":true},{"type":"concatenated_string","named":true},{"type":"dict_pattern","named":true},{"type":"dotted_name","named":true},{"type":"false","named":true},{"type":"float","named":true},{"type":"integer","named":true},{"type":"list_pattern","named":true},{"type":"none","named":true},{"type":"splat_pattern","named":true},{"type":"string","named":true},{"type":"true","named":true},{"type":"tuple_pattern","named":true},{"type":"union_pattern","named":true}]}},"union_type":{"type":"union_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true}]}},"while_statement":{"type":"while_statement","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else_clause","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"wildcard_import":{"type":"wildcard_import","named":true,"fields":{}},"with_clause":{"type":"with_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"with_item","named":true}]}},"with_item":{"type":"with_item","named":true,"fields":{"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"with_statement":{"type":"with_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"with_clause","named":true}]}},"yield":{"type":"yield","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"expression_list","named":true}]}},"comment":{"type":"comment","named":true},"ellipsis":{"type":"ellipsis","named":true},"escape_interpolation":{"type":"escape_interpolation","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"false":{"type":"false","named":true},"float":{"type":"float","named":true},"identifier":{"type":"identifier","named":true},"integer":{"type":"integer","named":true},"line_continuation":{"type":"line_continuation","named":true},"none":{"type":"none","named":true},"string_end":{"type":"string_end","named":true},"string_start":{"type":"string_start","named":true},"true":{"type":"true","named":true},"type_conversion":{"type":"type_conversion","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = pythonTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "break_statement"
  | "continue_statement"
  | "import_prefix"
  | "keyword_separator"
  | "pass_statement"
  | "positional_separator"
  | "wildcard_import"
  | "comment"
  | "ellipsis"
  | "escape_interpolation"
  | "escape_sequence"
  | "false"
  | "float"
  | "identifier"
  | "integer"
  | "line_continuation"
  | "none"
  | "string_end"
  | "string_start"
  | "true"
  | "type_conversion"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `_compound_statement`: `class_definition`, `decorated_definition`, `for_statement`, `function_definition`, `if_statement`, `match_statement`, … */
  export type CompoundStatement =
    | "class_definition"
    | "decorated_definition"
    | "for_statement"
    | "function_definition"
    | "if_statement"
    | "match_statement"
    | "try_statement"
    | "while_statement"
    | "with_statement";
  /** `_simple_statement`: `assert_statement`, `break_statement`, `continue_statement`, `delete_statement`, `exec_statement`, `expression_statement`, … */
  export type SimpleStatement =
    | "assert_statement"
    | "break_statement"
    | "continue_statement"
    | "delete_statement"
    | "exec_statement"
    | "expression_statement"
    | "future_import_statement"
    | "global_statement"
    | "import_from_statement"
    | "import_statement"
    | "nonlocal_statement"
    | "pass_statement"
    | "print_statement"
    | "raise_statement"
    | "return_statement"
    | "type_alias_statement";
  /** `expression`: `as_pattern`, `boolean_operator`, `comparison_operator`, `conditional_expression`, `lambda`, `named_expression`, … */
  export type Expression =
    | "as_pattern"
    | "boolean_operator"
    | "comparison_operator"
    | "conditional_expression"
    | "lambda"
    | "named_expression"
    | "not_operator"
    | Kind.PrimaryExpression;
  /** `parameter`: `default_parameter`, `dictionary_splat_pattern`, `identifier`, `keyword_separator`, `list_splat_pattern`, `positional_separator`, … */
  export type Parameter =
    | "default_parameter"
    | "dictionary_splat_pattern"
    | "identifier"
    | "keyword_separator"
    | "list_splat_pattern"
    | "positional_separator"
    | "tuple_pattern"
    | "typed_default_parameter"
    | "typed_parameter";
  /** `pattern`: `attribute`, `identifier`, `list_pattern`, `list_splat_pattern`, `subscript`, `tuple_pattern` */
  export type Pattern =
    | "attribute"
    | "identifier"
    | "list_pattern"
    | "list_splat_pattern"
    | "subscript"
    | "tuple_pattern";
  /** `primary_expression`: `attribute`, `await`, `binary_operator`, `call`, `concatenated_string`, `dictionary`, … */
  export type PrimaryExpression =
    | "attribute"
    | "await"
    | "binary_operator"
    | "call"
    | "concatenated_string"
    | "dictionary"
    | "dictionary_comprehension"
    | "ellipsis"
    | "false"
    | "float"
    | "generator_expression"
    | "identifier"
    | "integer"
    | "list"
    | "list_comprehension"
    | "list_splat"
    | "none"
    | "parenthesized_expression"
    | "set"
    | "set_comprehension"
    | "string"
    | "subscript"
    | "true"
    | "tuple"
    | "unary_operator";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.aliasedImport()`: a `aliased_import`.
   *
   * ```text
   * ‹name› as ‹alias›
   * ```
   */
  export interface AliasedImport {
    /** `identifier` */
    alias: Child<"identifier"> | Leaf | string;
    /** `dotted_name` */
    name: Child<"dotted_name">;
  }
  /**
   * The input of `b.argumentList()`: a `argument_list`.
   *
   * ```text
   * ( [(expression | list_splat | dictionary_splat | parenthesized_expression | keyword_argument) [, (expression | list_splat | dictionary_spla…
   * ```
   */
  export interface ArgumentList {
    /** The children, in order. Each is one of `dictionary_splat`, `expression`, `keyword_argument`, `list_splat`, `parenthesized_expression`, `yield` */
    children?: (
      | Child<
          | "dictionary_splat"
          | Kind.Expression
          | "keyword_argument"
          | "list_splat"
          | "parenthesized_expression"
          | "yield"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.asPattern()`: a `as_pattern`.
   *
   * ```text
   * expression as ‹alias›
   * ```
   */
  export interface AsPattern {
    /** `as_pattern_target` */
    alias?: Child<"as_pattern_target">;
    /** The children, in order. Each is one of `case_pattern`, `expression`, `identifier` */
    children: (Child<"case_pattern" | Kind.Expression | "identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.assertStatement()`: a `assert_statement`.
   *
   * ```text
   * assert expression [, expression…]
   * ```
   */
  export interface AssertStatement {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.assignment()`: a `assignment`.
   *
   * ```text
   * ‹left› (= ‹right› | : ‹type› | : ‹type› = ‹right›)
   * ```
   */
  export interface Assignment {
    /** One of `pattern`, `pattern_list` */
    left: Child<Kind.Pattern | "pattern_list"> | Leaf | string;
    /** One of `assignment`, `augmented_assignment`, `expression`, `expression_list`, `pattern_list`, `yield` */
    right?:
      | Child<
          | "assignment"
          | "augmented_assignment"
          | Kind.Expression
          | "expression_list"
          | "pattern_list"
          | "yield"
        >
      | Leaf
      | string;
    /** `type` */
    type?: Child<"type">;
  }
  /**
   * The input of `b.attribute()`: a `attribute`.
   *
   * ```text
   * ‹object› . ‹attribute›
   * ```
   */
  export interface Attribute {
    /** `identifier` */
    attribute: Child<"identifier"> | Leaf | string;
    /** `primary_expression` */
    object: Child<Kind.PrimaryExpression> | Leaf | string;
  }
  /**
   * The input of `b.augmentedAssignment()`: a `augmented_assignment`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface AugmentedAssignment {
    /** One of `pattern`, `pattern_list` */
    left: Child<Kind.Pattern | "pattern_list"> | Leaf | string;
    /** `%=`, `&=`, `**=`, `*=`, `+=`, `-=`, … */
    operator:
      | "%="
      | "&="
      | "**="
      | "*="
      | "+="
      | "-="
      | "//="
      | "/="
      | "<<="
      | ">>="
      | "@="
      | "^="
      | "|=";
    /** One of `assignment`, `augmented_assignment`, `expression`, `expression_list`, `pattern_list`, `yield` */
    right:
      | Child<
          | "assignment"
          | "augmented_assignment"
          | Kind.Expression
          | "expression_list"
          | "pattern_list"
          | "yield"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.await()`: a `await`.
   *
   * ```text
   * await primary_expression
   * ```
   */
  export interface Await {
    /** The children, in order. Each is `primary_expression` */
    children: (Child<Kind.PrimaryExpression> | Leaf | string)[];
  }
  /**
   * The input of `b.binaryOperator()`: a `binary_operator`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface BinaryOperator {
    /** `primary_expression` */
    left: Child<Kind.PrimaryExpression> | Leaf | string;
    /** `%`, `&`, `*`, `**`, `+`, `-`, … */
    operator: "%" | "&" | "*" | "**" | "+" | "-" | "/" | "//" | "<<" | ">>" | "@" | "^" | "|";
    /** `primary_expression` */
    right: Child<Kind.PrimaryExpression> | Leaf | string;
  }
  /**
   * The input of `b.block()`: a `block`.
   *
   * ```text
   * [[;…] [;]…]
   * ```
   */
  export interface Block {
    /** `case_clause` */
    alternative?: Many<Child<"case_clause">>;
    /** The children, in order. Each is one of `_compound_statement`, `_simple_statement` */
    children?: (Child<Kind.CompoundStatement | Kind.SimpleStatement> | Leaf | string)[];
  }
  /**
   * The input of `b.booleanOperator()`: a `boolean_operator`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface BooleanOperator {
    /** `expression` */
    left: Child<Kind.Expression> | Leaf | string;
    /** `and`, `or` */
    operator: "and" | "or";
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.call()`: a `call`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   */
  export interface Call {
    /** One of `argument_list`, `generator_expression`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list" | "generator_expression">;
    /** `primary_expression` */
    function: Child<Kind.PrimaryExpression> | Leaf | string;
  }
  /**
   * The input of `b.caseClause()`: a `case_clause`.
   *
   * ```text
   * case case_pattern [, case_pattern…] [,] [‹guard›] : ‹consequence›
   * ```
   */
  export interface CaseClause {
    /** `block` */
    consequence: Child<"block">;
    /** `if_clause` */
    guard?: Child<"if_clause">;
    /** The children, in order. Each is `case_pattern` */
    children: Child<"case_pattern">[];
  }
  /**
   * The input of `b.casePattern()`: a `case_pattern`.
   *
   * ```text
   * (as_pattern | keyword_pattern | (class_pattern | splat_pattern | union_pattern | list_pattern | tuple_pattern | dict_pattern | string | con…
   * ```
   */
  export interface CasePattern {
    /** The children, in order. Each is one of `as_pattern`, `class_pattern`, `complex_pattern`, `concatenated_string`, `dict_pattern`, `dotted_name`, … */
    children?: (
      | Child<
          | "as_pattern"
          | "class_pattern"
          | "complex_pattern"
          | "concatenated_string"
          | "dict_pattern"
          | "dotted_name"
          | "false"
          | "float"
          | "integer"
          | "keyword_pattern"
          | "list_pattern"
          | "none"
          | "splat_pattern"
          | "string"
          | "true"
          | "tuple_pattern"
          | "union_pattern"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.chevron()`: a `chevron`.
   *
   * ```text
   * >> expression
   * ```
   */
  export interface Chevron {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.classDefinition()`: a `class_definition`.
   *
   * ```text
   * class ‹name› [‹typeParameters›] [‹superclasses›] : ‹body›
   * ```
   */
  export interface ClassDefinition {
    /** `block` */
    body: Child<"block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    superclasses?: Child<"argument_list">;
    /** `type_parameter` */
    typeParameters?: Child<"type_parameter">;
  }
  /**
   * The input of `b.classPattern()`: a `class_pattern`.
   *
   * ```text
   * dotted_name ( [case_pattern [, case_pattern…] [,]] )
   * ```
   */
  export interface ClassPattern {
    /** The children, in order. Each is one of `case_pattern`, `dotted_name` */
    children: Child<"case_pattern" | "dotted_name">[];
  }
  /**
   * The input of `b.comparisonOperator()`: a `comparison_operator`.
   *
   * ```text
   * primary_expression ‹operators› primary_expression…
   * ```
   */
  export interface ComparisonOperator {
    /** `!=`, `<`, `<=`, `<>`, `==`, `>`, … */
    operators: Many<
      "!=" | "<" | "<=" | "<>" | "==" | ">" | ">=" | "in" | "is" | "is not" | "not in"
    >;
    /** The children, in order. Each is `primary_expression` */
    children: (Child<Kind.PrimaryExpression> | Leaf | string)[];
  }
  /**
   * The input of `b.complexPattern()`: a `complex_pattern`.
   *
   * ```text
   * [-] (integer | float) (+ | -) (integer | float)
   * ```
   */
  export interface ComplexPattern {
    /** The children, in order. Each is one of `float`, `integer` */
    children: (Child<"float" | "integer"> | Leaf | string)[];
  }
  /**
   * The input of `b.concatenatedString()`: a `concatenated_string`.
   *
   * ```text
   * string string…
   * ```
   */
  export interface ConcatenatedString {
    /** The children, in order. Each is `string` */
    children: Child<"string">[];
  }
  /**
   * The input of `b.conditionalExpression()`: a `conditional_expression`.
   *
   * ```text
   * expression if expression else expression
   * ```
   */
  export interface ConditionalExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.constrainedType()`: a `constrained_type`.
   *
   * ```text
   * type : type
   * ```
   */
  export interface ConstrainedType {
    /** The children, in order. Each is `type` */
    children: Child<"type">[];
  }
  /**
   * The input of `b.decoratedDefinition()`: a `decorated_definition`.
   *
   * ```text
   * decorator… ‹definition›
   * ```
   */
  export interface DecoratedDefinition {
    /** One of `class_definition`, `function_definition` */
    definition: Child<"class_definition" | "function_definition">;
    /** The children, in order. Each is `decorator` */
    children: Child<"decorator">[];
  }
  /**
   * The input of `b.decorator()`: a `decorator`.
   *
   * ```text
   * @ expression
   * ```
   */
  export interface Decorator {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.defaultParameter()`: a `default_parameter`.
   *
   * ```text
   * ‹name› = ‹value›
   * ```
   */
  export interface DefaultParameter {
    /** One of `identifier`, `tuple_pattern`. Leave it out for an empty `tuple_pattern`. */
    name?: Child<"identifier" | "tuple_pattern"> | Leaf | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.deleteStatement()`: a `delete_statement`.
   *
   * ```text
   * del (expression | expression_list)
   * ```
   */
  export interface DeleteStatement {
    /** The children, in order. Each is one of `expression`, `expression_list` */
    children: (Child<Kind.Expression | "expression_list"> | Leaf | string)[];
  }
  /**
   * The input of `b.dictPattern()`: a `dict_pattern`.
   *
   * ```text
   * { [(‹key› : ‹value› | splat_pattern) [, (‹key› : ‹value› | splat_pattern)…] [,]] }
   * ```
   */
  export interface DictPattern {
    /** One of `class_pattern`, `complex_pattern`, `concatenated_string`, `dict_pattern`, `dotted_name`, `false`, …, or `-`, `_`. Leave it out for an empty `dict_pattern`. */
    key?: Many<
      | Child<
          | "class_pattern"
          | "complex_pattern"
          | "concatenated_string"
          | "dict_pattern"
          | "dotted_name"
          | "false"
          | "float"
          | "integer"
          | "list_pattern"
          | "none"
          | "splat_pattern"
          | "string"
          | "true"
          | "tuple_pattern"
          | "union_pattern"
        >
      | Leaf
      | string
      | "-"
      | "_"
    >;
    /** `case_pattern` */
    value?: Many<Child<"case_pattern">>;
    /** The children, in order. Each is `splat_pattern` */
    children?: Child<"splat_pattern">[];
  }
  /**
   * The input of `b.dictionary()`: a `dictionary`.
   *
   * ```text
   * { [(pair | dictionary_splat) [, (pair | dictionary_splat)…]] [,] }
   * ```
   */
  export interface Dictionary {
    /** The children, in order. Each is one of `dictionary_splat`, `pair` */
    children?: Child<"dictionary_splat" | "pair">[];
  }
  /**
   * The input of `b.dictionaryComprehension()`: a `dictionary_comprehension`.
   *
   * ```text
   * { ‹body› for_in_clause [(for_in_clause | if_clause)…] }
   * ```
   */
  export interface DictionaryComprehension {
    /** `pair` */
    body: Child<"pair">;
    /** The children, in order. Each is one of `for_in_clause`, `if_clause` */
    children: Child<"for_in_clause" | "if_clause">[];
  }
  /**
   * The input of `b.dictionarySplat()`: a `dictionary_splat`.
   *
   * ```text
   * ** expression
   * ```
   */
  export interface DictionarySplat {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.dictionarySplatPattern()`: a `dictionary_splat_pattern`.
   *
   * ```text
   * ** (identifier | keyword_identifier | subscript | attribute)
   * ```
   */
  export interface DictionarySplatPattern {
    /** The children, in order. Each is one of `attribute`, `identifier`, `subscript` */
    children: (Child<"attribute" | "identifier" | "subscript"> | Leaf | string)[];
  }
  /**
   * The input of `b.dottedName()`: a `dotted_name`.
   *
   * ```text
   * identifier [. identifier…]
   * ```
   */
  export interface DottedName {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.elifClause()`: a `elif_clause`.
   *
   * ```text
   * elif ‹condition› : ‹consequence›
   * ```
   */
  export interface ElifClause {
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
    /** `block` */
    consequence: Child<"block">;
  }
  /**
   * The input of `b.elseClause()`: a `else_clause`.
   *
   * ```text
   * else : ‹body›
   * ```
   */
  export interface ElseClause {
    /** `block` */
    body: Child<"block">;
  }
  /**
   * The input of `b.exceptClause()`: a `except_clause`.
   *
   * ```text
   * except [*] [‹value› [as ‹alias›] | ‹value› [, ‹value›…]] : block
   * ```
   */
  export interface ExceptClause {
    /** `expression` */
    alias?: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    value?: Many<Child<Kind.Expression> | Leaf | string>;
    /** The children, in order. Each is `block` */
    children: Child<"block">[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
  }
  /**
   * The input of `b.execStatement()`: a `exec_statement`.
   *
   * ```text
   * exec ‹code› [in expression [, expression…]]
   * ```
   */
  export interface ExecStatement {
    /** One of `identifier`, `string` */
    code: Child<"identifier" | "string"> | Leaf | string;
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.expressionList()`: a `expression_list`.
   *
   * ```text
   * expression (, | , expression… [,])
   * ```
   */
  export interface ExpressionList {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.expressionStatement()`: a `expression_statement`.
   *
   * ```text
   * (expression | expression [, expression…] [,] | assignment | augmented_assignment | yield)
   * ```
   */
  export interface ExpressionStatement {
    /** The children, in order. Each is one of `assignment`, `augmented_assignment`, `expression`, `yield` */
    children: (
      | Child<"assignment" | "augmented_assignment" | Kind.Expression | "yield">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.finallyClause()`: a `finally_clause`.
   *
   * ```text
   * finally : block
   * ```
   */
  export interface FinallyClause {
    /** The children, in order. Each is `block` */
    children: Child<"block">[];
  }
  /**
   * The input of `b.forInClause()`: a `for_in_clause`.
   *
   * ```text
   * [async] for ‹left› in ‹right› [,]
   * ```
   */
  export interface ForInClause {
    /** One of `pattern`, `pattern_list` */
    left: Child<Kind.Pattern | "pattern_list"> | Leaf | string;
    /** `expression`, or `,` */
    right: Many<Child<Kind.Expression> | Leaf | string | ",">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.forStatement()`: a `for_statement`.
   *
   * ```text
   * [async] for ‹left› in ‹right› : ‹body› [‹alternative›]
   * ```
   */
  export interface ForStatement {
    /** `else_clause` */
    alternative?: Child<"else_clause">;
    /** `block` */
    body: Child<"block">;
    /** One of `pattern`, `pattern_list` */
    left: Child<Kind.Pattern | "pattern_list"> | Leaf | string;
    /** One of `expression`, `expression_list` */
    right: Child<Kind.Expression | "expression_list"> | Leaf | string;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.formatExpression()`: a `format_expression`.
   *
   * ```text
   * interpolation
   * ```
   */
  export interface FormatExpression {
    /** One of `expression`, `expression_list`, `pattern_list`, `yield` */
    expression:
      | Child<Kind.Expression | "expression_list" | "pattern_list" | "yield">
      | Leaf
      | string;
    /** `format_specifier` */
    formatSpecifier?: Child<"format_specifier">;
    /** `type_conversion` */
    typeConversion?: Child<"type_conversion"> | Leaf | string;
  }
  /**
   * The input of `b.formatSpecifier()`: a `format_specifier`.
   *
   * ```text
   * : [(‹text› | format_expression)…]
   * ```
   */
  export interface FormatSpecifier {
    /** The children, in order. Each is `format_expression` */
    children?: Child<"format_expression">[];
  }
  /**
   * The input of `b.functionDefinition()`: a `function_definition`.
   *
   * ```text
   * [async] def ‹name› [‹typeParameters›] ‹parameters› [-> ‹returnType›] : ‹body›
   * ```
   */
  export interface FunctionDefinition {
    /** `block` */
    body: Child<"block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `parameters`. Leave it out for an empty `parameters`. */
    parameters?: Child<"parameters">;
    /** `type` */
    returnType?: Child<"type">;
    /** `type_parameter` */
    typeParameters?: Child<"type_parameter">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.futureImportStatement()`: a `future_import_statement`.
   *
   * ```text
   * from __future__ import (‹name› [, ‹name›…] [,] | ( ‹name› [, ‹name›…] [,] ))
   * ```
   */
  export interface FutureImportStatement {
    /** One of `aliased_import`, `dotted_name` */
    name: Many<Child<"aliased_import" | "dotted_name">>;
  }
  /**
   * The input of `b.generatorExpression()`: a `generator_expression`.
   *
   * ```text
   * ( ‹body› for_in_clause [(for_in_clause | if_clause)…] )
   * ```
   */
  export interface GeneratorExpression {
    /** `expression` */
    body: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `for_in_clause`, `if_clause` */
    children: Child<"for_in_clause" | "if_clause">[];
  }
  /**
   * The input of `b.genericType()`: a `generic_type`.
   *
   * ```text
   * identifier type_parameter
   * ```
   */
  export interface GenericType {
    /** The children, in order. Each is one of `identifier`, `type_parameter` */
    children: (Child<"identifier" | "type_parameter"> | Leaf | string)[];
  }
  /**
   * The input of `b.globalStatement()`: a `global_statement`.
   *
   * ```text
   * global identifier [, identifier…]
   * ```
   */
  export interface GlobalStatement {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.ifClause()`: a `if_clause`.
   *
   * ```text
   * if expression
   * ```
   */
  export interface IfClause {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.ifStatement()`: a `if_statement`.
   *
   * ```text
   * if ‹condition› : ‹consequence› [‹alternative›…] [‹alternative›]
   * ```
   */
  export interface IfStatement {
    /** One of `elif_clause`, `else_clause` */
    alternative?: Many<Child<"elif_clause" | "else_clause">>;
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
    /** `block` */
    consequence: Child<"block">;
  }
  /**
   * The input of `b.importFromStatement()`: a `import_from_statement`.
   *
   * ```text
   * from ‹moduleName› import (wildcard_import | ‹name› [, ‹name›…] [,] | ( ‹name› [, ‹name›…] [,] ))
   * ```
   */
  export interface ImportFromStatement {
    /** One of `dotted_name`, `relative_import` */
    moduleName: Child<"dotted_name" | "relative_import">;
    /** One of `aliased_import`, `dotted_name` */
    name?: Many<Child<"aliased_import" | "dotted_name">>;
    /** The children, in order. Each is `wildcard_import` */
    children?: (Child<"wildcard_import"> | Leaf | string)[];
  }
  /**
   * The input of `b.importStatement()`: a `import_statement`.
   *
   * ```text
   * import ‹name› [, ‹name›…] [,]
   * ```
   */
  export interface ImportStatement {
    /** One of `aliased_import`, `dotted_name` */
    name: Many<Child<"aliased_import" | "dotted_name">>;
  }
  /**
   * The input of `b.interpolation()`: a `interpolation`.
   *
   * ```text
   * { ‹expression› [=] [‹typeConversion›] [‹formatSpecifier›] }
   * ```
   */
  export interface Interpolation {
    /** One of `expression`, `expression_list`, `pattern_list`, `yield` */
    expression:
      | Child<Kind.Expression | "expression_list" | "pattern_list" | "yield">
      | Leaf
      | string;
    /** `format_specifier` */
    formatSpecifier?: Child<"format_specifier">;
    /** `type_conversion` */
    typeConversion?: Child<"type_conversion"> | Leaf | string;
  }
  /**
   * The input of `b.keywordArgument()`: a `keyword_argument`.
   *
   * ```text
   * ‹name› = ‹value›
   * ```
   */
  export interface KeywordArgument {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.keywordPattern()`: a `keyword_pattern`.
   *
   * ```text
   * identifier = (class_pattern | splat_pattern | union_pattern | list_pattern | tuple_pattern | dict_pattern | string | concatenated_string | …
   * ```
   */
  export interface KeywordPattern {
    /** The children, in order. Each is one of `class_pattern`, `complex_pattern`, `concatenated_string`, `dict_pattern`, `dotted_name`, `false`, … */
    children?: (
      | Child<
          | "class_pattern"
          | "complex_pattern"
          | "concatenated_string"
          | "dict_pattern"
          | "dotted_name"
          | "false"
          | "float"
          | "identifier"
          | "integer"
          | "list_pattern"
          | "none"
          | "splat_pattern"
          | "string"
          | "true"
          | "tuple_pattern"
          | "union_pattern"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.lambda()`: a `lambda`.
   *
   * ```text
   * lambda [‹parameters›] : ‹body›
   * ```
   */
  export interface Lambda {
    /** `expression` */
    body: Child<Kind.Expression> | Leaf | string;
    /** `lambda_parameters` */
    parameters?: Child<"lambda_parameters">;
  }
  /**
   * The input of `b.lambdaParameters()`: a `lambda_parameters`.
   *
   * ```text
   * parameter [, parameter…] [,]
   * ```
   */
  export interface LambdaParameters {
    /** The children, in order. Each is `parameter` */
    children: (Child<Kind.Parameter> | Leaf | string)[];
  }
  /**
   * The input of `b.list()`: a `list`.
   *
   * ```text
   * [ [(expression | yield | list_splat | parenthesized_list_splat) [, (expression | yield | list_splat | parenthesized_list_splat)…] [,]] ]
   * ```
   */
  export interface List {
    /** The children, in order. Each is one of `expression`, `list_splat`, `parenthesized_list_splat`, `parenthesized_expression`, `yield` */
    children?: (
      | Child<
          | Kind.Expression
          | "list_splat"
          | "parenthesized_list_splat"
          | "parenthesized_expression"
          | "yield"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.listComprehension()`: a `list_comprehension`.
   *
   * ```text
   * [ ‹body› for_in_clause [(for_in_clause | if_clause)…] ]
   * ```
   */
  export interface ListComprehension {
    /** `expression` */
    body: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `for_in_clause`, `if_clause` */
    children: Child<"for_in_clause" | "if_clause">[];
  }
  /**
   * The input of `b.listPattern()`: a `list_pattern`.
   *
   * ```text
   * [ [pattern [, pattern…] [,]] ]
   * ```
   */
  export interface ListPattern {
    /** The children, in order. Each is one of `case_pattern`, `pattern` */
    children?: (Child<"case_pattern" | Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.listSplat()`: a `list_splat`.
   *
   * ```text
   * * expression
   * ```
   */
  export interface ListSplat {
    /** The children, in order. Each is one of `attribute`, `expression`, `identifier`, `subscript` */
    children: (Child<"attribute" | Kind.Expression | "identifier" | "subscript"> | Leaf | string)[];
  }
  /**
   * The input of `b.listSplatPattern()`: a `list_splat_pattern`.
   *
   * ```text
   * * (identifier | keyword_identifier | subscript | attribute)
   * ```
   */
  export interface ListSplatPattern {
    /** The children, in order. Each is one of `attribute`, `identifier`, `subscript` */
    children: (Child<"attribute" | "identifier" | "subscript"> | Leaf | string)[];
  }
  /**
   * The input of `b.matchStatement()`: a `match_statement`.
   *
   * ```text
   * match ‹subject› [, ‹subject›…] [,] : ‹body›
   * ```
   */
  export interface MatchStatement {
    /** `block` */
    body: Child<"block">;
    /** `expression` */
    subject: Many<Child<Kind.Expression> | Leaf | string>;
  }
  /**
   * The input of `b.memberType()`: a `member_type`.
   *
   * ```text
   * type . identifier
   * ```
   */
  export interface MemberType {
    /** The children, in order. Each is one of `identifier`, `type` */
    children: (Child<"identifier" | "type"> | Leaf | string)[];
  }
  /**
   * The input of `b.module()`: a `module`.
   *
   * ```text
   * [[;…] [;]…]
   * ```
   */
  export interface Module {
    /** The children, in order. Each is one of `_compound_statement`, `_simple_statement` */
    children?: (Child<Kind.CompoundStatement | Kind.SimpleStatement> | Leaf | string)[];
  }
  /**
   * The input of `b.namedExpression()`: a `named_expression`.
   *
   * ```text
   * ‹name› := ‹value›
   * ```
   */
  export interface NamedExpression {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.nonlocalStatement()`: a `nonlocal_statement`.
   *
   * ```text
   * nonlocal identifier [, identifier…]
   * ```
   */
  export interface NonlocalStatement {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.notOperator()`: a `not_operator`.
   *
   * ```text
   * not ‹argument›
   * ```
   */
  export interface NotOperator {
    /** `expression` */
    argument: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.pair()`: a `pair`.
   *
   * ```text
   * ‹key› : ‹value›
   * ```
   */
  export interface Pair {
    /** `expression` */
    key: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.parameters()`: a `parameters`.
   *
   * ```text
   * ( [parameter [, parameter…] [,]] )
   * ```
   */
  export interface Parameters {
    /** The children, in order. Each is `parameter` */
    children?: (Child<Kind.Parameter> | Leaf | string)[];
  }
  /**
   * The input of `b.parenthesizedExpression()`: a `parenthesized_expression`.
   *
   * ```text
   * ( (expression | yield) )
   * ```
   */
  export interface ParenthesizedExpression {
    /** The children, in order. Each is one of `expression`, `list_splat`, `parenthesized_expression`, `yield` */
    children: (
      | Child<Kind.Expression | "list_splat" | "parenthesized_expression" | "yield">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.parenthesizedListSplat()`: a `parenthesized_list_splat`.
   *
   * ```text
   * ( (parenthesized_expression | list_splat) )
   * ```
   */
  export interface ParenthesizedListSplat {
    /** The children, in order. Each is one of `list_splat`, `parenthesized_expression`, `expression`, `yield` */
    children: (
      | Child<"list_splat" | "parenthesized_expression" | Kind.Expression | "yield">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.patternList()`: a `pattern_list`.
   *
   * ```text
   * pattern (, | , pattern… [,])
   * ```
   */
  export interface PatternList {
    /** The children, in order. Each is `pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.printStatement()`: a `print_statement`.
   *
   * ```text
   * (print chevron [, ‹argument›…] [,] | print ‹argument› [, ‹argument›…] [,])
   * ```
   */
  export interface PrintStatement {
    /** `expression` */
    argument?: Many<Child<Kind.Expression> | Leaf | string>;
    /** The children, in order. Each is `chevron` */
    children?: Child<"chevron">[];
    /** Prints the `print` keyword. */
    print?: boolean;
  }
  /**
   * The input of `b.raiseStatement()`: a `raise_statement`.
   *
   * ```text
   * raise [expression | expression_list] [from ‹cause›]
   * ```
   */
  export interface RaiseStatement {
    /** `expression` */
    cause?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `expression`, `expression_list` */
    children?: (Child<Kind.Expression | "expression_list"> | Leaf | string)[];
  }
  /**
   * The input of `b.relativeImport()`: a `relative_import`.
   *
   * ```text
   * import_prefix [dotted_name]
   * ```
   */
  export interface RelativeImport {
    /** The children, in order. Each is one of `dotted_name`, `import_prefix` */
    children: (Child<"dotted_name" | "import_prefix"> | Leaf | string)[];
  }
  /**
   * The input of `b.returnStatement()`: a `return_statement`.
   *
   * ```text
   * return [expression | expression_list]
   * ```
   */
  export interface ReturnStatement {
    /** The children, in order. Each is one of `expression`, `expression_list` */
    children?: (Child<Kind.Expression | "expression_list"> | Leaf | string)[];
  }
  /**
   * The input of `b.set()`: a `set`.
   *
   * ```text
   * { (expression | yield | list_splat | parenthesized_list_splat) [, (expression | yield | list_splat | parenthesized_list_splat)…] [,] }
   * ```
   */
  export interface Set {
    /** The children, in order. Each is one of `expression`, `list_splat`, `parenthesized_list_splat`, `parenthesized_expression`, `yield` */
    children: (
      | Child<
          | Kind.Expression
          | "list_splat"
          | "parenthesized_list_splat"
          | "parenthesized_expression"
          | "yield"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.setComprehension()`: a `set_comprehension`.
   *
   * ```text
   * { ‹body› for_in_clause [(for_in_clause | if_clause)…] }
   * ```
   */
  export interface SetComprehension {
    /** `expression` */
    body: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `for_in_clause`, `if_clause` */
    children: Child<"for_in_clause" | "if_clause">[];
  }
  /**
   * The input of `b.slice()`: a `slice`.
   *
   * ```text
   * [expression] : [expression] [: [expression]]
   * ```
   */
  export interface Slice {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.splatPattern()`: a `splat_pattern`.
   *
   * ```text
   * (* | **) (identifier | _)
   * ```
   */
  export interface SplatPattern {
    /** The children, in order. Each is `identifier` */
    children?: (Child<"identifier"> | Leaf | string)[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
  }
  /**
   * The input of `b.splatType()`: a `splat_type`.
   *
   * ```text
   * (* | **) identifier
   * ```
   */
  export interface SplatType {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
  }
  /**
   * The input of `b.stringContent()`: a `string_content`.
   *
   * ```text
   * (escape_sequence | \)…
   * ```
   */
  export interface StringContent {
    /** The children, in order. Each is one of `escape_interpolation`, `escape_sequence` */
    children?: (Child<"escape_interpolation" | "escape_sequence"> | Leaf | string)[];
  }
  /**
   * The input of `b.subscript()`: a `subscript`.
   *
   * ```text
   * ‹value› [ ‹subscript› [, ‹subscript›…] [,] ]
   * ```
   */
  export interface Subscript {
    /** One of `expression`, `slice` */
    subscript: Many<Child<Kind.Expression | "slice"> | Leaf | string>;
    /** `primary_expression` */
    value: Child<Kind.PrimaryExpression> | Leaf | string;
  }
  /**
   * The input of `b.tryStatement()`: a `try_statement`.
   *
   * ```text
   * try : ‹body› [except_clause…] [else_clause] [finally_clause]
   * ```
   */
  export interface TryStatement {
    /** `block` */
    body: Child<"block">;
    /** The children, in order. Each is one of `else_clause`, `except_clause`, `finally_clause` */
    children?: Child<"else_clause" | "except_clause" | "finally_clause">[];
  }
  /**
   * The input of `b.tuple()`: a `tuple`.
   *
   * ```text
   * ( [(expression | yield | list_splat | parenthesized_list_splat) [, (expression | yield | list_splat | parenthesized_list_splat)…] [,]] )
   * ```
   */
  export interface Tuple {
    /** The children, in order. Each is one of `expression`, `list_splat`, `parenthesized_list_splat`, `parenthesized_expression`, `yield` */
    children?: (
      | Child<
          | Kind.Expression
          | "list_splat"
          | "parenthesized_list_splat"
          | "parenthesized_expression"
          | "yield"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.tuplePattern()`: a `tuple_pattern`.
   *
   * ```text
   * ( [pattern [, pattern…] [,]] )
   * ```
   */
  export interface TuplePattern {
    /** The children, in order. Each is one of `case_pattern`, `pattern` */
    children?: (Child<"case_pattern" | Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.type()`: a `type`.
   *
   * ```text
   * (expression | splat_type | generic_type | union_type | constrained_type | member_type)
   * ```
   */
  export interface Type {
    /** The children, in order. Each is one of `constrained_type`, `expression`, `generic_type`, `member_type`, `splat_type`, `union_type` */
    children: (
      | Child<
          | "constrained_type"
          | Kind.Expression
          | "generic_type"
          | "member_type"
          | "splat_type"
          | "union_type"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.typeAliasStatement()`: a `type_alias_statement`.
   *
   * ```text
   * type ‹left› = ‹right›
   * ```
   */
  export interface TypeAliasStatement {
    /** `type` */
    left: Child<"type">;
    /** `type` */
    right: Child<"type">;
  }
  /**
   * The input of `b.typeParameter()`: a `type_parameter`.
   *
   * ```text
   * [ type [, type…] [,] ]
   * ```
   */
  export interface TypeParameter {
    /** The children, in order. Each is `type` */
    children: Child<"type">[];
  }
  /**
   * The input of `b.typedDefaultParameter()`: a `typed_default_parameter`.
   *
   * ```text
   * ‹name› : ‹type› = ‹value›
   * ```
   */
  export interface TypedDefaultParameter {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `type` */
    type: Child<"type">;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.typedParameter()`: a `typed_parameter`.
   *
   * ```text
   * (identifier | list_splat_pattern | dictionary_splat_pattern) : ‹type›
   * ```
   */
  export interface TypedParameter {
    /** `type` */
    type: Child<"type">;
    /** The children, in order. Each is one of `dictionary_splat_pattern`, `identifier`, `list_splat_pattern` */
    children: (
      | Child<"dictionary_splat_pattern" | "identifier" | "list_splat_pattern">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.unaryOperator()`: a `unary_operator`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   */
  export interface UnaryOperator {
    /** `primary_expression` */
    argument: Child<Kind.PrimaryExpression> | Leaf | string;
    /** `+`, `-`, `~` */
    operator: "+" | "-" | "~";
  }
  /**
   * The input of `b.unionPattern()`: a `union_pattern`.
   *
   * ```text
   * (class_pattern | splat_pattern | union_pattern | list_pattern | tuple_pattern | dict_pattern | string | concatenated_string | true | false …
   * ```
   */
  export interface UnionPattern {
    /** The children, in order. Each is one of `class_pattern`, `complex_pattern`, `concatenated_string`, `dict_pattern`, `dotted_name`, `false`, … */
    children?: (
      | Child<
          | "class_pattern"
          | "complex_pattern"
          | "concatenated_string"
          | "dict_pattern"
          | "dotted_name"
          | "false"
          | "float"
          | "integer"
          | "list_pattern"
          | "none"
          | "splat_pattern"
          | "string"
          | "true"
          | "tuple_pattern"
          | "union_pattern"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.unionType()`: a `union_type`.
   *
   * ```text
   * type | type
   * ```
   */
  export interface UnionType {
    /** The children, in order. Each is `type` */
    children: Child<"type">[];
  }
  /**
   * The input of `b.whileStatement()`: a `while_statement`.
   *
   * ```text
   * while ‹condition› : ‹body› [‹alternative›]
   * ```
   */
  export interface WhileStatement {
    /** `else_clause` */
    alternative?: Child<"else_clause">;
    /** `block` */
    body: Child<"block">;
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.withClause()`: a `with_clause`.
   *
   * ```text
   * (with_item [, with_item…] [,] | ( with_item [, with_item…] [,] ))
   * ```
   */
  export interface WithClause {
    /** The children, in order. Each is `with_item` */
    children: Child<"with_item">[];
  }
  /**
   * The input of `b.withItem()`: a `with_item`.
   *
   * ```text
   * ‹value›
   * ```
   */
  export interface WithItem {
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.withStatement()`: a `with_statement`.
   *
   * ```text
   * [async] with with_clause : ‹body›
   * ```
   */
  export interface WithStatement {
    /** `block` */
    body: Child<"block">;
    /** The children, in order. Each is `with_clause` */
    children: Child<"with_clause">[];
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.yield()`: a `yield`.
   *
   * ```text
   * yield (from expression | [expression | expression_list])
   * ```
   */
  export interface Yield {
    /** The children, in order. Each is one of `expression`, `expression_list` */
    children?: (Child<Kind.Expression | "expression_list"> | Leaf | string)[];
    /** Prints the `from` keyword. */
    from?: boolean;
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `aliased_import`.
   *
   * ```text
   * ‹name› as ‹alias›
   * ```
   *
   * Required: `alias`, `name`.
   */
  aliasedImport(input: Input.AliasedImport): Built<"aliased_import">;
  /**
   * Builds a `argument_list`.
   *
   * ```text
   * ( [(expression | list_splat | dictionary_splat | parenthesized_expression | keyword_argument) [, (expression | list_splat | dictionary_spla…
   * ```
   *
   * Optional: `children`.
   */
  argumentList(
    input?:
      | Input.ArgumentList
      | (
          | Child<
              | "dictionary_splat"
              | Kind.Expression
              | "keyword_argument"
              | "list_splat"
              | "parenthesized_expression"
              | "yield"
            >
          | Leaf
          | string
        )[],
  ): Built<"argument_list">;
  /**
   * Builds a `as_pattern`.
   *
   * ```text
   * expression as ‹alias›
   * ```
   *
   * Required: `children`.
   * Optional: `alias`.
   */
  asPattern(
    input:
      | Input.AsPattern
      | (Child<"case_pattern" | Kind.Expression | "identifier"> | Leaf | string)[],
  ): Built<"as_pattern">;
  /**
   * Builds a `assert_statement`.
   *
   * ```text
   * assert expression [, expression…]
   * ```
   *
   * Required: `children`.
   */
  assertStatement(
    input: Input.AssertStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"assert_statement">;
  /**
   * Builds a `assignment`.
   *
   * ```text
   * ‹left› (= ‹right› | : ‹type› | : ‹type› = ‹right›)
   * ```
   *
   * Required: `left`.
   * Optional: `right`, `type`.
   */
  assignment(input: Input.Assignment): Built<"assignment">;
  /**
   * Builds a `attribute`.
   *
   * ```text
   * ‹object› . ‹attribute›
   * ```
   *
   * Required: `attribute`, `object`.
   */
  attribute(input: Input.Attribute): Built<"attribute">;
  /**
   * Builds a `augmented_assignment`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  augmentedAssignment(input: Input.AugmentedAssignment): Built<"augmented_assignment">;
  /**
   * Builds a `await`.
   *
   * ```text
   * await primary_expression
   * ```
   *
   * Required: `children`.
   */
  await(input: Input.Await | (Child<Kind.PrimaryExpression> | Leaf | string)[]): Built<"await">;
  /**
   * Builds a `binary_operator`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  binaryOperator(input: Input.BinaryOperator): Built<"binary_operator">;
  /**
   * Builds a `block`.
   *
   * ```text
   * [[;…] [;]…]
   * ```
   *
   * Optional: `alternative`, `children`.
   */
  block(
    input?: Input.Block | (Child<Kind.CompoundStatement | Kind.SimpleStatement> | Leaf | string)[],
  ): Built<"block">;
  /**
   * Builds a `boolean_operator`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  booleanOperator(input: Input.BooleanOperator): Built<"boolean_operator">;
  /**
   * A `break_statement`, from its text.
   *
   * ```text
   * break
   * ```
   */
  breakStatement(text?: string): Built<"break_statement">;
  /**
   * Builds a `call`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   *
   * Required: `function`.
   * Optional: `arguments`.
   */
  call(input: Input.Call): Built<"call">;
  /**
   * Builds a `case_clause`.
   *
   * ```text
   * case case_pattern [, case_pattern…] [,] [‹guard›] : ‹consequence›
   * ```
   *
   * Required: `consequence`, `children`.
   * Optional: `guard`.
   */
  caseClause(input: Input.CaseClause): Built<"case_clause">;
  /**
   * Builds a `case_pattern`.
   *
   * ```text
   * (as_pattern | keyword_pattern | (class_pattern | splat_pattern | union_pattern | list_pattern | tuple_pattern | dict_pattern | string | con…
   * ```
   *
   * Optional: `children`.
   */
  casePattern(
    input?:
      | Input.CasePattern
      | (
          | Child<
              | "as_pattern"
              | "class_pattern"
              | "complex_pattern"
              | "concatenated_string"
              | "dict_pattern"
              | "dotted_name"
              | "false"
              | "float"
              | "integer"
              | "keyword_pattern"
              | "list_pattern"
              | "none"
              | "splat_pattern"
              | "string"
              | "true"
              | "tuple_pattern"
              | "union_pattern"
            >
          | Leaf
          | string
        )[],
  ): Built<"case_pattern">;
  /**
   * Builds a `chevron`.
   *
   * ```text
   * >> expression
   * ```
   *
   * Required: `children`.
   */
  chevron(input: Input.Chevron | (Child<Kind.Expression> | Leaf | string)[]): Built<"chevron">;
  /**
   * Builds a `class_definition`.
   *
   * ```text
   * class ‹name› [‹typeParameters›] [‹superclasses›] : ‹body›
   * ```
   *
   * Required: `body`, `name`.
   * Optional: `superclasses`, `typeParameters`.
   */
  classDefinition(input: Input.ClassDefinition): Built<"class_definition">;
  /**
   * Builds a `class_pattern`.
   *
   * ```text
   * dotted_name ( [case_pattern [, case_pattern…] [,]] )
   * ```
   *
   * Required: `children`.
   */
  classPattern(
    input: Input.ClassPattern | Child<"case_pattern" | "dotted_name">[],
  ): Built<"class_pattern">;
  /**
   * Builds a `comparison_operator`.
   *
   * ```text
   * primary_expression ‹operators› primary_expression…
   * ```
   *
   * Required: `operators`, `children`.
   */
  comparisonOperator(input: Input.ComparisonOperator): Built<"comparison_operator">;
  /**
   * Builds a `complex_pattern`.
   *
   * ```text
   * [-] (integer | float) (+ | -) (integer | float)
   * ```
   *
   * Required: `children`.
   */
  complexPattern(
    input: Input.ComplexPattern | (Child<"float" | "integer"> | Leaf | string)[],
  ): Built<"complex_pattern">;
  /**
   * Builds a `concatenated_string`.
   *
   * ```text
   * string string…
   * ```
   *
   * Required: `children`.
   */
  concatenatedString(
    input: Input.ConcatenatedString | Child<"string">[],
  ): Built<"concatenated_string">;
  /**
   * Builds a `conditional_expression`.
   *
   * ```text
   * expression if expression else expression
   * ```
   *
   * Required: `children`.
   */
  conditionalExpression(
    input: Input.ConditionalExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"conditional_expression">;
  /**
   * Builds a `constrained_type`.
   *
   * ```text
   * type : type
   * ```
   *
   * Required: `children`.
   */
  constrainedType(input: Input.ConstrainedType | Child<"type">[]): Built<"constrained_type">;
  /**
   * A `continue_statement`, from its text.
   *
   * ```text
   * continue
   * ```
   */
  continueStatement(text?: string): Built<"continue_statement">;
  /**
   * Builds a `decorated_definition`.
   *
   * ```text
   * decorator… ‹definition›
   * ```
   *
   * Required: `definition`, `children`.
   */
  decoratedDefinition(input: Input.DecoratedDefinition): Built<"decorated_definition">;
  /**
   * Builds a `decorator`.
   *
   * ```text
   * @ expression
   * ```
   *
   * Required: `children`.
   */
  decorator(
    input: Input.Decorator | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"decorator">;
  /**
   * Builds a `default_parameter`.
   *
   * ```text
   * ‹name› = ‹value›
   * ```
   *
   * Required: `value`.
   * Optional: `name`.
   */
  defaultParameter(input: Input.DefaultParameter): Built<"default_parameter">;
  /**
   * Builds a `delete_statement`.
   *
   * ```text
   * del (expression | expression_list)
   * ```
   *
   * Required: `children`.
   */
  deleteStatement(
    input: Input.DeleteStatement | (Child<Kind.Expression | "expression_list"> | Leaf | string)[],
  ): Built<"delete_statement">;
  /**
   * Builds a `dict_pattern`.
   *
   * ```text
   * { [(‹key› : ‹value› | splat_pattern) [, (‹key› : ‹value› | splat_pattern)…] [,]] }
   * ```
   *
   * Optional: `key`, `value`, `children`.
   */
  dictPattern(input?: Input.DictPattern | Child<"splat_pattern">[]): Built<"dict_pattern">;
  /**
   * Builds a `dictionary`.
   *
   * ```text
   * { [(pair | dictionary_splat) [, (pair | dictionary_splat)…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  dictionary(input?: Input.Dictionary | Child<"dictionary_splat" | "pair">[]): Built<"dictionary">;
  /**
   * Builds a `dictionary_comprehension`.
   *
   * ```text
   * { ‹body› for_in_clause [(for_in_clause | if_clause)…] }
   * ```
   *
   * Required: `body`, `children`.
   */
  dictionaryComprehension(input: Input.DictionaryComprehension): Built<"dictionary_comprehension">;
  /**
   * Builds a `dictionary_splat`.
   *
   * ```text
   * ** expression
   * ```
   *
   * Required: `children`.
   */
  dictionarySplat(
    input: Input.DictionarySplat | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"dictionary_splat">;
  /**
   * Builds a `dictionary_splat_pattern`.
   *
   * ```text
   * ** (identifier | keyword_identifier | subscript | attribute)
   * ```
   *
   * Required: `children`.
   */
  dictionarySplatPattern(
    input:
      | Input.DictionarySplatPattern
      | (Child<"attribute" | "identifier" | "subscript"> | Leaf | string)[],
  ): Built<"dictionary_splat_pattern">;
  /**
   * Builds a `dotted_name`.
   *
   * ```text
   * identifier [. identifier…]
   * ```
   *
   * Required: `children`.
   */
  dottedName(
    input: Input.DottedName | (Child<"identifier"> | Leaf | string)[],
  ): Built<"dotted_name">;
  /**
   * Builds a `elif_clause`.
   *
   * ```text
   * elif ‹condition› : ‹consequence›
   * ```
   *
   * Required: `condition`, `consequence`.
   */
  elifClause(input: Input.ElifClause): Built<"elif_clause">;
  /**
   * Builds a `else_clause`.
   *
   * ```text
   * else : ‹body›
   * ```
   *
   * Required: `body`.
   */
  elseClause(input: Input.ElseClause): Built<"else_clause">;
  /**
   * Builds a `except_clause`.
   *
   * ```text
   * except [*] [‹value› [as ‹alias›] | ‹value› [, ‹value›…]] : block
   * ```
   *
   * Required: `children`.
   * Optional: `alias`, `value`.
   * Keywords: `*`.
   */
  exceptClause(input: Input.ExceptClause | Child<"block">[]): Built<"except_clause">;
  /**
   * Builds a `exec_statement`.
   *
   * ```text
   * exec ‹code› [in expression [, expression…]]
   * ```
   *
   * Required: `code`.
   * Optional: `children`.
   */
  execStatement(input: Input.ExecStatement): Built<"exec_statement">;
  /**
   * Builds a `expression_list`.
   *
   * ```text
   * expression (, | , expression… [,])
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
   * ```text
   * (expression | expression [, expression…] [,] | assignment | augmented_assignment | yield)
   * ```
   *
   * Required: `children`.
   */
  expressionStatement(
    input:
      | Input.ExpressionStatement
      | (
          | Child<"assignment" | "augmented_assignment" | Kind.Expression | "yield">
          | Leaf
          | string
        )[],
  ): Built<"expression_statement">;
  /**
   * Builds a `finally_clause`.
   *
   * ```text
   * finally : block
   * ```
   *
   * Required: `children`.
   */
  finallyClause(input: Input.FinallyClause | Child<"block">[]): Built<"finally_clause">;
  /**
   * Builds a `for_in_clause`.
   *
   * ```text
   * [async] for ‹left› in ‹right› [,]
   * ```
   *
   * Required: `left`, `right`.
   * Keywords: `async`.
   */
  forInClause(input: Input.ForInClause): Built<"for_in_clause">;
  /**
   * Builds a `for_statement`.
   *
   * ```text
   * [async] for ‹left› in ‹right› : ‹body› [‹alternative›]
   * ```
   *
   * Required: `body`, `left`, `right`.
   * Optional: `alternative`.
   * Keywords: `async`.
   */
  forStatement(input: Input.ForStatement): Built<"for_statement">;
  /**
   * Builds a `format_expression`.
   *
   * ```text
   * interpolation
   * ```
   *
   * Required: `expression`.
   * Optional: `formatSpecifier`, `typeConversion`.
   */
  formatExpression(input: Input.FormatExpression): Built<"format_expression">;
  /**
   * Builds a `format_specifier`.
   *
   * ```text
   * : [(‹text› | format_expression)…]
   * ```
   *
   * Optional: `children`.
   */
  formatSpecifier(
    input?: Input.FormatSpecifier | Child<"format_expression">[],
  ): Built<"format_specifier">;
  /**
   * Builds a `function_definition`.
   *
   * ```text
   * [async] def ‹name› [‹typeParameters›] ‹parameters› [-> ‹returnType›] : ‹body›
   * ```
   *
   * Required: `body`, `name`.
   * Optional: `parameters`, `returnType`, `typeParameters`.
   * Keywords: `async`.
   */
  functionDefinition(input: Input.FunctionDefinition): Built<"function_definition">;
  /**
   * Builds a `future_import_statement`.
   *
   * ```text
   * from __future__ import (‹name› [, ‹name›…] [,] | ( ‹name› [, ‹name›…] [,] ))
   * ```
   *
   * Required: `name`.
   */
  futureImportStatement(input: Input.FutureImportStatement): Built<"future_import_statement">;
  /**
   * Builds a `generator_expression`.
   *
   * ```text
   * ( ‹body› for_in_clause [(for_in_clause | if_clause)…] )
   * ```
   *
   * Required: `body`, `children`.
   */
  generatorExpression(input: Input.GeneratorExpression): Built<"generator_expression">;
  /**
   * Builds a `generic_type`.
   *
   * ```text
   * identifier type_parameter
   * ```
   *
   * Required: `children`.
   */
  genericType(
    input: Input.GenericType | (Child<"identifier" | "type_parameter"> | Leaf | string)[],
  ): Built<"generic_type">;
  /**
   * Builds a `global_statement`.
   *
   * ```text
   * global identifier [, identifier…]
   * ```
   *
   * Required: `children`.
   */
  globalStatement(
    input: Input.GlobalStatement | (Child<"identifier"> | Leaf | string)[],
  ): Built<"global_statement">;
  /**
   * Builds a `if_clause`.
   *
   * ```text
   * if expression
   * ```
   *
   * Required: `children`.
   */
  ifClause(input: Input.IfClause | (Child<Kind.Expression> | Leaf | string)[]): Built<"if_clause">;
  /**
   * Builds a `if_statement`.
   *
   * ```text
   * if ‹condition› : ‹consequence› [‹alternative›…] [‹alternative›]
   * ```
   *
   * Required: `condition`, `consequence`.
   * Optional: `alternative`.
   */
  ifStatement(input: Input.IfStatement): Built<"if_statement">;
  /**
   * Builds a `import_from_statement`.
   *
   * ```text
   * from ‹moduleName› import (wildcard_import | ‹name› [, ‹name›…] [,] | ( ‹name› [, ‹name›…] [,] ))
   * ```
   *
   * Required: `moduleName`.
   * Optional: `name`, `children`.
   */
  importFromStatement(input: Input.ImportFromStatement): Built<"import_from_statement">;
  /**
   * A `import_prefix`, from its text.
   *
   * ```text
   * .…
   * ```
   */
  importPrefix(text?: string): Built<"import_prefix">;
  /**
   * Builds a `import_statement`.
   *
   * ```text
   * import ‹name› [, ‹name›…] [,]
   * ```
   *
   * Required: `name`.
   */
  importStatement(input: Input.ImportStatement): Built<"import_statement">;
  /**
   * Builds a `interpolation`.
   *
   * ```text
   * { ‹expression› [=] [‹typeConversion›] [‹formatSpecifier›] }
   * ```
   *
   * Required: `expression`.
   * Optional: `formatSpecifier`, `typeConversion`.
   */
  interpolation(input: Input.Interpolation): Built<"interpolation">;
  /**
   * Builds a `keyword_argument`.
   *
   * ```text
   * ‹name› = ‹value›
   * ```
   *
   * Required: `name`, `value`.
   */
  keywordArgument(input: Input.KeywordArgument): Built<"keyword_argument">;
  /**
   * Builds a `keyword_pattern`.
   *
   * ```text
   * identifier = (class_pattern | splat_pattern | union_pattern | list_pattern | tuple_pattern | dict_pattern | string | concatenated_string | …
   * ```
   *
   * Optional: `children`.
   */
  keywordPattern(
    input?:
      | Input.KeywordPattern
      | (
          | Child<
              | "class_pattern"
              | "complex_pattern"
              | "concatenated_string"
              | "dict_pattern"
              | "dotted_name"
              | "false"
              | "float"
              | "identifier"
              | "integer"
              | "list_pattern"
              | "none"
              | "splat_pattern"
              | "string"
              | "true"
              | "tuple_pattern"
              | "union_pattern"
            >
          | Leaf
          | string
        )[],
  ): Built<"keyword_pattern">;
  /**
   * A `keyword_separator`, from its text.
   *
   * ```text
   * *
   * ```
   */
  keywordSeparator(text?: string): Built<"keyword_separator">;
  /**
   * Builds a `lambda`.
   *
   * ```text
   * lambda [‹parameters›] : ‹body›
   * ```
   *
   * Required: `body`.
   * Optional: `parameters`.
   */
  lambda(input: Input.Lambda): Built<"lambda">;
  /**
   * Builds a `lambda_parameters`.
   *
   * ```text
   * parameter [, parameter…] [,]
   * ```
   *
   * Required: `children`.
   */
  lambdaParameters(
    input: Input.LambdaParameters | (Child<Kind.Parameter> | Leaf | string)[],
  ): Built<"lambda_parameters">;
  /**
   * Builds a `list`.
   *
   * ```text
   * [ [(expression | yield | list_splat | parenthesized_list_splat) [, (expression | yield | list_splat | parenthesized_list_splat)…] [,]] ]
   * ```
   *
   * Optional: `children`.
   */
  list(
    input?:
      | Input.List
      | (
          | Child<
              | Kind.Expression
              | "list_splat"
              | "parenthesized_list_splat"
              | "parenthesized_expression"
              | "yield"
            >
          | Leaf
          | string
        )[],
  ): Built<"list">;
  /**
   * Builds a `list_comprehension`.
   *
   * ```text
   * [ ‹body› for_in_clause [(for_in_clause | if_clause)…] ]
   * ```
   *
   * Required: `body`, `children`.
   */
  listComprehension(input: Input.ListComprehension): Built<"list_comprehension">;
  /**
   * Builds a `list_pattern`.
   *
   * ```text
   * [ [pattern [, pattern…] [,]] ]
   * ```
   *
   * Optional: `children`.
   */
  listPattern(
    input?: Input.ListPattern | (Child<"case_pattern" | Kind.Pattern> | Leaf | string)[],
  ): Built<"list_pattern">;
  /**
   * Builds a `list_splat`.
   *
   * ```text
   * * expression
   * ```
   *
   * Required: `children`.
   */
  listSplat(
    input:
      | Input.ListSplat
      | (Child<"attribute" | Kind.Expression | "identifier" | "subscript"> | Leaf | string)[],
  ): Built<"list_splat">;
  /**
   * Builds a `list_splat_pattern`.
   *
   * ```text
   * * (identifier | keyword_identifier | subscript | attribute)
   * ```
   *
   * Required: `children`.
   */
  listSplatPattern(
    input:
      | Input.ListSplatPattern
      | (Child<"attribute" | "identifier" | "subscript"> | Leaf | string)[],
  ): Built<"list_splat_pattern">;
  /**
   * Builds a `match_statement`.
   *
   * ```text
   * match ‹subject› [, ‹subject›…] [,] : ‹body›
   * ```
   *
   * Required: `body`, `subject`.
   */
  matchStatement(input: Input.MatchStatement): Built<"match_statement">;
  /**
   * Builds a `member_type`.
   *
   * ```text
   * type . identifier
   * ```
   *
   * Required: `children`.
   */
  memberType(
    input: Input.MemberType | (Child<"identifier" | "type"> | Leaf | string)[],
  ): Built<"member_type">;
  /**
   * Builds a `module`.
   *
   * ```text
   * [[;…] [;]…]
   * ```
   *
   * Optional: `children`.
   */
  module(
    input?: Input.Module | (Child<Kind.CompoundStatement | Kind.SimpleStatement> | Leaf | string)[],
  ): Built<"module">;
  /**
   * Builds a `named_expression`.
   *
   * ```text
   * ‹name› := ‹value›
   * ```
   *
   * Required: `name`, `value`.
   */
  namedExpression(input: Input.NamedExpression): Built<"named_expression">;
  /**
   * Builds a `nonlocal_statement`.
   *
   * ```text
   * nonlocal identifier [, identifier…]
   * ```
   *
   * Required: `children`.
   */
  nonlocalStatement(
    input: Input.NonlocalStatement | (Child<"identifier"> | Leaf | string)[],
  ): Built<"nonlocal_statement">;
  /**
   * Builds a `not_operator`.
   *
   * ```text
   * not ‹argument›
   * ```
   *
   * Required: `argument`.
   */
  notOperator(input: Input.NotOperator): Built<"not_operator">;
  /**
   * Builds a `pair`.
   *
   * ```text
   * ‹key› : ‹value›
   * ```
   *
   * Required: `key`, `value`.
   */
  pair(input: Input.Pair): Built<"pair">;
  /**
   * Builds a `parameters`.
   *
   * ```text
   * ( [parameter [, parameter…] [,]] )
   * ```
   *
   * Optional: `children`.
   */
  parameters(
    input?: Input.Parameters | (Child<Kind.Parameter> | Leaf | string)[],
  ): Built<"parameters">;
  /**
   * Builds a `parenthesized_expression`.
   *
   * ```text
   * ( (expression | yield) )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedExpression(
    input:
      | Input.ParenthesizedExpression
      | (
          | Child<Kind.Expression | "list_splat" | "parenthesized_expression" | "yield">
          | Leaf
          | string
        )[],
  ): Built<"parenthesized_expression">;
  /**
   * Builds a `parenthesized_list_splat`.
   *
   * ```text
   * ( (parenthesized_expression | list_splat) )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedListSplat(
    input:
      | Input.ParenthesizedListSplat
      | (
          | Child<"list_splat" | "parenthesized_expression" | Kind.Expression | "yield">
          | Leaf
          | string
        )[],
  ): Built<"parenthesized_list_splat">;
  /**
   * A `pass_statement`, from its text.
   *
   * ```text
   * pass
   * ```
   */
  passStatement(text?: string): Built<"pass_statement">;
  /**
   * Builds a `pattern_list`.
   *
   * ```text
   * pattern (, | , pattern… [,])
   * ```
   *
   * Required: `children`.
   */
  patternList(
    input: Input.PatternList | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"pattern_list">;
  /**
   * A `positional_separator`, from its text.
   *
   * ```text
   * /
   * ```
   */
  positionalSeparator(text?: string): Built<"positional_separator">;
  /**
   * Builds a `print_statement`.
   *
   * ```text
   * (print chevron [, ‹argument›…] [,] | print ‹argument› [, ‹argument›…] [,])
   * ```
   *
   * Optional: `argument`, `children`.
   * Keywords: `print`.
   */
  printStatement(input?: Input.PrintStatement | Child<"chevron">[]): Built<"print_statement">;
  /**
   * Builds a `raise_statement`.
   *
   * ```text
   * raise [expression | expression_list] [from ‹cause›]
   * ```
   *
   * Optional: `cause`, `children`.
   */
  raiseStatement(
    input?: Input.RaiseStatement | (Child<Kind.Expression | "expression_list"> | Leaf | string)[],
  ): Built<"raise_statement">;
  /**
   * Builds a `relative_import`.
   *
   * ```text
   * import_prefix [dotted_name]
   * ```
   *
   * Required: `children`.
   */
  relativeImport(
    input: Input.RelativeImport | (Child<"dotted_name" | "import_prefix"> | Leaf | string)[],
  ): Built<"relative_import">;
  /**
   * Builds a `return_statement`.
   *
   * ```text
   * return [expression | expression_list]
   * ```
   *
   * Optional: `children`.
   */
  returnStatement(
    input?: Input.ReturnStatement | (Child<Kind.Expression | "expression_list"> | Leaf | string)[],
  ): Built<"return_statement">;
  /**
   * Builds a `set`.
   *
   * ```text
   * { (expression | yield | list_splat | parenthesized_list_splat) [, (expression | yield | list_splat | parenthesized_list_splat)…] [,] }
   * ```
   *
   * Required: `children`.
   */
  set(
    input:
      | Input.Set
      | (
          | Child<
              | Kind.Expression
              | "list_splat"
              | "parenthesized_list_splat"
              | "parenthesized_expression"
              | "yield"
            >
          | Leaf
          | string
        )[],
  ): Built<"set">;
  /**
   * Builds a `set_comprehension`.
   *
   * ```text
   * { ‹body› for_in_clause [(for_in_clause | if_clause)…] }
   * ```
   *
   * Required: `body`, `children`.
   */
  setComprehension(input: Input.SetComprehension): Built<"set_comprehension">;
  /**
   * Builds a `slice`.
   *
   * ```text
   * [expression] : [expression] [: [expression]]
   * ```
   *
   * Optional: `children`.
   */
  slice(input?: Input.Slice | (Child<Kind.Expression> | Leaf | string)[]): Built<"slice">;
  /**
   * Builds a `splat_pattern`.
   *
   * ```text
   * (* | **) (identifier | _)
   * ```
   *
   * Optional: `children`.
   * Keywords: `*`.
   */
  splatPattern(
    input?: Input.SplatPattern | (Child<"identifier"> | Leaf | string)[],
  ): Built<"splat_pattern">;
  /**
   * Builds a `splat_type`.
   *
   * ```text
   * (* | **) identifier
   * ```
   *
   * Required: `children`.
   * Keywords: `*`.
   */
  splatType(input: Input.SplatType | (Child<"identifier"> | Leaf | string)[]): Built<"splat_type">;
  /** A `string` literal holding `value`, escaped and quoted like the file's strings, or with `options.quote`. */
  string(value: string, options?: { quote?: string }): Built<"string">;
  /**
   * Builds a `string_content`.
   *
   * ```text
   * (escape_sequence | \)…
   * ```
   *
   * Optional: `children`.
   */
  stringContent(
    input?:
      | Input.StringContent
      | (Child<"escape_interpolation" | "escape_sequence"> | Leaf | string)[],
  ): Built<"string_content">;
  /**
   * Builds a `subscript`.
   *
   * ```text
   * ‹value› [ ‹subscript› [, ‹subscript›…] [,] ]
   * ```
   *
   * Required: `subscript`, `value`.
   */
  subscript(input: Input.Subscript): Built<"subscript">;
  /**
   * Builds a `try_statement`.
   *
   * ```text
   * try : ‹body› [except_clause…] [else_clause] [finally_clause]
   * ```
   *
   * Required: `body`.
   * Optional: `children`.
   */
  tryStatement(input: Input.TryStatement): Built<"try_statement">;
  /**
   * Builds a `tuple`.
   *
   * ```text
   * ( [(expression | yield | list_splat | parenthesized_list_splat) [, (expression | yield | list_splat | parenthesized_list_splat)…] [,]] )
   * ```
   *
   * Optional: `children`.
   */
  tuple(
    input?:
      | Input.Tuple
      | (
          | Child<
              | Kind.Expression
              | "list_splat"
              | "parenthesized_list_splat"
              | "parenthesized_expression"
              | "yield"
            >
          | Leaf
          | string
        )[],
  ): Built<"tuple">;
  /**
   * Builds a `tuple_pattern`.
   *
   * ```text
   * ( [pattern [, pattern…] [,]] )
   * ```
   *
   * Optional: `children`.
   */
  tuplePattern(
    input?: Input.TuplePattern | (Child<"case_pattern" | Kind.Pattern> | Leaf | string)[],
  ): Built<"tuple_pattern">;
  /**
   * Builds a `type`.
   *
   * ```text
   * (expression | splat_type | generic_type | union_type | constrained_type | member_type)
   * ```
   *
   * Required: `children`.
   */
  type(
    input:
      | Input.Type
      | (
          | Child<
              | "constrained_type"
              | Kind.Expression
              | "generic_type"
              | "member_type"
              | "splat_type"
              | "union_type"
            >
          | Leaf
          | string
        )[],
  ): Built<"type">;
  /**
   * Builds a `type_alias_statement`.
   *
   * ```text
   * type ‹left› = ‹right›
   * ```
   *
   * Required: `left`, `right`.
   */
  typeAliasStatement(input: Input.TypeAliasStatement): Built<"type_alias_statement">;
  /**
   * Builds a `type_parameter`.
   *
   * ```text
   * [ type [, type…] [,] ]
   * ```
   *
   * Required: `children`.
   */
  typeParameter(input: Input.TypeParameter | Child<"type">[]): Built<"type_parameter">;
  /**
   * Builds a `typed_default_parameter`.
   *
   * ```text
   * ‹name› : ‹type› = ‹value›
   * ```
   *
   * Required: `name`, `type`, `value`.
   */
  typedDefaultParameter(input: Input.TypedDefaultParameter): Built<"typed_default_parameter">;
  /**
   * Builds a `typed_parameter`.
   *
   * ```text
   * (identifier | list_splat_pattern | dictionary_splat_pattern) : ‹type›
   * ```
   *
   * Required: `type`, `children`.
   */
  typedParameter(input: Input.TypedParameter): Built<"typed_parameter">;
  /**
   * Builds a `unary_operator`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   *
   * Required: `argument`, `operator`.
   */
  unaryOperator(input: Input.UnaryOperator): Built<"unary_operator">;
  /**
   * Builds a `union_pattern`.
   *
   * ```text
   * (class_pattern | splat_pattern | union_pattern | list_pattern | tuple_pattern | dict_pattern | string | concatenated_string | true | false …
   * ```
   *
   * Optional: `children`.
   */
  unionPattern(
    input?:
      | Input.UnionPattern
      | (
          | Child<
              | "class_pattern"
              | "complex_pattern"
              | "concatenated_string"
              | "dict_pattern"
              | "dotted_name"
              | "false"
              | "float"
              | "integer"
              | "list_pattern"
              | "none"
              | "splat_pattern"
              | "string"
              | "true"
              | "tuple_pattern"
              | "union_pattern"
            >
          | Leaf
          | string
        )[],
  ): Built<"union_pattern">;
  /**
   * Builds a `union_type`.
   *
   * ```text
   * type | type
   * ```
   *
   * Required: `children`.
   */
  unionType(input: Input.UnionType | Child<"type">[]): Built<"union_type">;
  /**
   * Builds a `while_statement`.
   *
   * ```text
   * while ‹condition› : ‹body› [‹alternative›]
   * ```
   *
   * Required: `body`, `condition`.
   * Optional: `alternative`.
   */
  whileStatement(input: Input.WhileStatement): Built<"while_statement">;
  /**
   * A `wildcard_import`, from its text.
   *
   * ```text
   * *
   * ```
   */
  wildcardImport(text?: string): Built<"wildcard_import">;
  /**
   * Builds a `with_clause`.
   *
   * ```text
   * (with_item [, with_item…] [,] | ( with_item [, with_item…] [,] ))
   * ```
   *
   * Required: `children`.
   */
  withClause(input: Input.WithClause | Child<"with_item">[]): Built<"with_clause">;
  /**
   * Builds a `with_item`.
   *
   * ```text
   * ‹value›
   * ```
   *
   * Required: `value`.
   */
  withItem(input: Input.WithItem): Built<"with_item">;
  /**
   * Builds a `with_statement`.
   *
   * ```text
   * [async] with with_clause : ‹body›
   * ```
   *
   * Required: `body`, `children`.
   * Keywords: `async`.
   */
  withStatement(input: Input.WithStatement): Built<"with_statement">;
  /**
   * Builds a `yield`.
   *
   * ```text
   * yield (from expression | [expression | expression_list])
   * ```
   *
   * Optional: `children`.
   * Keywords: `from`.
   */
  yield(
    input?: Input.Yield | (Child<Kind.Expression | "expression_list"> | Leaf | string)[],
  ): Built<"yield">;
  /**
   * A `comment`, from its text.
   *
   * ```text
   * # ‹text›
   * ```
   */
  comment(text?: string): Built<"comment">;
  /**
   * A `ellipsis`, from its text.
   *
   * ```text
   * ...
   * ```
   */
  ellipsis(text?: string): Built<"ellipsis">;
  /** A `escape_interpolation`, from its text. */
  escapeInterpolation(text?: string): Built<"escape_interpolation">;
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
   * False
   * ```
   */
  false(text?: string): Built<"false">;
  /**
   * A `float`, from its text.
   *
   * ```text
   * (‹text›… . [‹text›…] [‹text› ‹text›…] | [‹text›…] . ‹text›… [‹text› ‹text›…] | ‹text›… ‹text› ‹text›…) [‹text›]
   * ```
   */
  float(text?: string): Built<"float">;
  /**
   * A `identifier`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  identifier(text?: string): Built<"identifier">;
  /**
   * A `integer`, from its text.
   *
   * ```text
   * ((0x | 0X) ‹text›… [‹text›] | (0o | 0O) ‹text›… [‹text›] | (0b | 0B) ‹text›… [‹text›] | ‹text›… [‹text›])
   * ```
   */
  integer(text?: string): Built<"integer">;
  /**
   * A `line_continuation`, from its text.
   *
   * ```text
   * \  
   * ```
   */
  lineContinuation(text?: string): Built<"line_continuation">;
  /**
   * A `none`, from its text.
   *
   * ```text
   * None
   * ```
   */
  none(text?: string): Built<"none">;
  /** A `string_end`, from its text. */
  stringEnd(text?: string): Built<"string_end">;
  /** A `string_start`, from its text. */
  stringStart(text?: string): Built<"string_start">;
  /**
   * A `true`, from its text.
   *
   * ```text
   * True
   * ```
   */
  true(text?: string): Built<"true">;
  /**
   * A `type_conversion`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  typeConversion(text?: string): Built<"type_conversion">;
}
