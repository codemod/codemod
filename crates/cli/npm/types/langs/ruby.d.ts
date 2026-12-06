// Auto-generated from tree-sitter-ruby
/* eslint-disable */
/* prettier-ignore */
type rubyTypes = {"_arg":{"type":"_arg","named":true,"subtypes":[{"type":"_primary","named":true},{"type":"assignment","named":true},{"type":"binary","named":true},{"type":"conditional","named":true},{"type":"operator_assignment","named":true},{"type":"range","named":true},{"type":"unary","named":true}]},"_call_operator":{"type":"_call_operator","named":true,"subtypes":[]},"_expression":{"type":"_expression","named":true,"subtypes":[{"type":"_arg","named":true},{"type":"assignment","named":true},{"type":"binary","named":true},{"type":"break","named":true},{"type":"call","named":true},{"type":"match_pattern","named":true},{"type":"next","named":true},{"type":"operator_assignment","named":true},{"type":"return","named":true},{"type":"test_pattern","named":true},{"type":"unary","named":true},{"type":"yield","named":true}]},"_lhs":{"type":"_lhs","named":true,"subtypes":[{"type":"_variable","named":true},{"type":"call","named":true},{"type":"element_reference","named":true},{"type":"false","named":true},{"type":"nil","named":true},{"type":"scope_resolution","named":true},{"type":"true","named":true}]},"_method_name":{"type":"_method_name","named":true,"subtypes":[{"type":"_nonlocal_variable","named":true},{"type":"constant","named":true},{"type":"delimited_symbol","named":true},{"type":"identifier","named":true},{"type":"operator","named":true},{"type":"setter","named":true},{"type":"simple_symbol","named":true}]},"_nonlocal_variable":{"type":"_nonlocal_variable","named":true,"subtypes":[{"type":"class_variable","named":true},{"type":"global_variable","named":true},{"type":"instance_variable","named":true}]},"_pattern_constant":{"type":"_pattern_constant","named":true,"subtypes":[{"type":"constant","named":true},{"type":"scope_resolution","named":true}]},"_pattern_expr":{"type":"_pattern_expr","named":true,"subtypes":[{"type":"_pattern_expr_basic","named":true},{"type":"alternative_pattern","named":true},{"type":"as_pattern","named":true}]},"_pattern_expr_basic":{"type":"_pattern_expr_basic","named":true,"subtypes":[{"type":"_pattern_constant","named":true},{"type":"_pattern_primitive","named":true},{"type":"array_pattern","named":true},{"type":"expression_reference_pattern","named":true},{"type":"find_pattern","named":true},{"type":"hash_pattern","named":true},{"type":"identifier","named":true},{"type":"parenthesized_pattern","named":true},{"type":"range","named":true},{"type":"variable_reference_pattern","named":true}]},"_pattern_primitive":{"type":"_pattern_primitive","named":true,"subtypes":[{"type":"_simple_numeric","named":true},{"type":"delimited_symbol","named":true},{"type":"encoding","named":true},{"type":"false","named":true},{"type":"file","named":true},{"type":"heredoc_beginning","named":true},{"type":"lambda","named":true},{"type":"line","named":true},{"type":"nil","named":true},{"type":"regex","named":true},{"type":"self","named":true},{"type":"simple_symbol","named":true},{"type":"string","named":true},{"type":"string_array","named":true},{"type":"subshell","named":true},{"type":"symbol_array","named":true},{"type":"true","named":true},{"type":"unary","named":true}]},"_pattern_top_expr_body":{"type":"_pattern_top_expr_body","named":true,"subtypes":[{"type":"_pattern_expr","named":true},{"type":"array_pattern","named":true},{"type":"find_pattern","named":true},{"type":"hash_pattern","named":true}]},"_primary":{"type":"_primary","named":true,"subtypes":[{"type":"_lhs","named":true},{"type":"_simple_numeric","named":true},{"type":"array","named":true},{"type":"begin","named":true},{"type":"break","named":true},{"type":"call","named":true},{"type":"case","named":true},{"type":"case_match","named":true},{"type":"chained_string","named":true},{"type":"character","named":true},{"type":"class","named":true},{"type":"delimited_symbol","named":true},{"type":"for","named":true},{"type":"hash","named":true},{"type":"heredoc_beginning","named":true},{"type":"if","named":true},{"type":"lambda","named":true},{"type":"method","named":true},{"type":"module","named":true},{"type":"next","named":true},{"type":"parenthesized_statements","named":true},{"type":"redo","named":true},{"type":"regex","named":true},{"type":"retry","named":true},{"type":"return","named":true},{"type":"simple_symbol","named":true},{"type":"singleton_class","named":true},{"type":"singleton_method","named":true},{"type":"string","named":true},{"type":"string_array","named":true},{"type":"subshell","named":true},{"type":"symbol_array","named":true},{"type":"unary","named":true},{"type":"unless","named":true},{"type":"until","named":true},{"type":"while","named":true},{"type":"yield","named":true}]},"_simple_numeric":{"type":"_simple_numeric","named":true,"subtypes":[{"type":"complex","named":true},{"type":"float","named":true},{"type":"integer","named":true},{"type":"rational","named":true}]},"_statement":{"type":"_statement","named":true,"subtypes":[{"type":"_expression","named":true},{"type":"alias","named":true},{"type":"begin_block","named":true},{"type":"end_block","named":true},{"type":"if_modifier","named":true},{"type":"rescue_modifier","named":true},{"type":"undef","named":true},{"type":"unless_modifier","named":true},{"type":"until_modifier","named":true},{"type":"while_modifier","named":true}]},"_variable":{"type":"_variable","named":true,"subtypes":[{"type":"_nonlocal_variable","named":true},{"type":"constant","named":true},{"type":"identifier","named":true},{"type":"self","named":true},{"type":"super","named":true}]},"alias":{"type":"alias","named":true,"fields":{"alias":{"multiple":false,"required":true,"types":[{"type":"_method_name","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"_method_name","named":true}]}}},"alternative_pattern":{"type":"alternative_pattern","named":true,"fields":{"alternatives":{"multiple":true,"required":true,"types":[{"type":"_pattern_expr_basic","named":true}]}}},"argument_list":{"type":"argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_expression","named":true},{"type":"block_argument","named":true},{"type":"forward_argument","named":true},{"type":"hash_splat_argument","named":true},{"type":"pair","named":true},{"type":"splat_argument","named":true}]}},"array":{"type":"array","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_expression","named":true},{"type":"block_argument","named":true},{"type":"forward_argument","named":true},{"type":"hash_splat_argument","named":true},{"type":"pair","named":true},{"type":"splat_argument","named":true}]}},"array_pattern":{"type":"array_pattern","named":true,"fields":{"class":{"multiple":false,"required":false,"types":[{"type":"_pattern_constant","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"_pattern_expr","named":true},{"type":"splat_parameter","named":true}]}},"as_pattern":{"type":"as_pattern","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_pattern_expr","named":true}]}}},"assignment":{"type":"assignment","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"_lhs","named":true},{"type":"left_assignment_list","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true},{"type":"rescue_modifier","named":true},{"type":"right_assignment_list","named":true},{"type":"splat_argument","named":true}]}}},"bare_string":{"type":"bare_string","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"escape_sequence","named":true},{"type":"interpolation","named":true},{"type":"string_content","named":true}]}},"bare_symbol":{"type":"bare_symbol","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"escape_sequence","named":true},{"type":"interpolation","named":true},{"type":"string_content","named":true}]}},"begin":{"type":"begin","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"else","named":true},{"type":"empty_statement","named":true},{"type":"ensure","named":true},{"type":"rescue","named":true}]}},"begin_block":{"type":"begin_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"empty_statement","named":true}]}},"binary":{"type":"binary","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true},{"type":"_simple_numeric","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"block":{"type":"block","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"block_body","named":true}]},"parameters":{"multiple":false,"required":false,"types":[{"type":"block_parameters","named":true}]}}},"block_argument":{"type":"block_argument","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"_arg","named":true}]}},"block_body":{"type":"block_body","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_statement","named":true},{"type":"empty_statement","named":true}]}},"block_parameter":{"type":"block_parameter","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}}},"block_parameters":{"type":"block_parameters","named":true,"fields":{"locals":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"block_parameter","named":true},{"type":"destructured_parameter","named":true},{"type":"forward_parameter","named":true},{"type":"hash_splat_nil","named":true},{"type":"hash_splat_parameter","named":true},{"type":"identifier","named":true},{"type":"keyword_parameter","named":true},{"type":"optional_parameter","named":true},{"type":"splat_parameter","named":true}]}},"body_statement":{"type":"body_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_statement","named":true},{"type":"else","named":true},{"type":"empty_statement","named":true},{"type":"ensure","named":true},{"type":"rescue","named":true}]}},"break":{"type":"break","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]}},"call":{"type":"call","named":true,"fields":{"arguments":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]},"block":{"multiple":false,"required":false,"types":[{"type":"block","named":true},{"type":"do_block","named":true}]},"method":{"multiple":false,"required":false,"types":[{"type":"_variable","named":true},{"type":"operator","named":true}]},"operator":{"multiple":false,"required":false,"types":[{"type":"_call_operator","named":true}]},"receiver":{"multiple":false,"required":false,"types":[{"type":"_primary","named":true}]}}},"case":{"type":"case","named":true,"fields":{"value":{"multiple":false,"required":false,"types":[{"type":"_statement","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"else","named":true},{"type":"when","named":true}]}},"case_match":{"type":"case_match","named":true,"fields":{"clauses":{"multiple":true,"required":true,"types":[{"type":"in_clause","named":true}]},"else":{"multiple":false,"required":false,"types":[{"type":"else","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]}}},"chained_string":{"type":"chained_string","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"string","named":true}]}},"class":{"type":"class","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"body_statement","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"constant","named":true},{"type":"scope_resolution","named":true}]},"superclass":{"multiple":false,"required":false,"types":[{"type":"superclass","named":true}]}}},"complex":{"type":"complex","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"float","named":true},{"type":"integer","named":true},{"type":"rational","named":true}]}},"conditional":{"type":"conditional","named":true,"fields":{"alternative":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true}]}}},"constant":{"type":"constant","named":true,"fields":{}},"delimited_symbol":{"type":"delimited_symbol","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"interpolation","named":true},{"type":"string_content","named":true}]}},"destructured_left_assignment":{"type":"destructured_left_assignment","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_lhs","named":true},{"type":"destructured_left_assignment","named":true},{"type":"rest_assignment","named":true}]}},"destructured_parameter":{"type":"destructured_parameter","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"block_parameter","named":true},{"type":"destructured_parameter","named":true},{"type":"forward_parameter","named":true},{"type":"hash_splat_nil","named":true},{"type":"hash_splat_parameter","named":true},{"type":"identifier","named":true},{"type":"keyword_parameter","named":true},{"type":"optional_parameter","named":true},{"type":"splat_parameter","named":true}]}},"do":{"type":"do","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"empty_statement","named":true}]}},"do_block":{"type":"do_block","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"body_statement","named":true}]},"parameters":{"multiple":false,"required":false,"types":[{"type":"block_parameters","named":true}]}}},"element_reference":{"type":"element_reference","named":true,"fields":{"block":{"multiple":false,"required":false,"types":[{"type":"block","named":true},{"type":"do_block","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"_primary","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"_expression","named":true},{"type":"block_argument","named":true},{"type":"forward_argument","named":true},{"type":"hash_splat_argument","named":true},{"type":"pair","named":true},{"type":"splat_argument","named":true}]}},"else":{"type":"else","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"empty_statement","named":true}]}},"elsif":{"type":"elsif","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else","named":true},{"type":"elsif","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]},"consequence":{"multiple":false,"required":false,"types":[{"type":"then","named":true}]}}},"empty_statement":{"type":"empty_statement","named":true,"fields":{}},"end_block":{"type":"end_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"empty_statement","named":true}]}},"ensure":{"type":"ensure","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"empty_statement","named":true}]}},"exception_variable":{"type":"exception_variable","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_lhs","named":true}]}},"exceptions":{"type":"exceptions","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_arg","named":true},{"type":"splat_argument","named":true}]}},"expression_reference_pattern":{"type":"expression_reference_pattern","named":true,"fields":{"value":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"find_pattern":{"type":"find_pattern","named":true,"fields":{"class":{"multiple":false,"required":false,"types":[{"type":"_pattern_constant","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"_pattern_expr","named":true},{"type":"splat_parameter","named":true}]}},"for":{"type":"for","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"do","named":true}]},"pattern":{"multiple":false,"required":true,"types":[{"type":"_lhs","named":true},{"type":"left_assignment_list","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"in","named":true}]}}},"forward_argument":{"type":"forward_argument","named":true,"fields":{}},"forward_parameter":{"type":"forward_parameter","named":true,"fields":{}},"hash":{"type":"hash","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"hash_splat_argument","named":true},{"type":"pair","named":true}]}},"hash_key_symbol":{"type":"hash_key_symbol","named":true,"fields":{}},"hash_pattern":{"type":"hash_pattern","named":true,"fields":{"class":{"multiple":false,"required":false,"types":[{"type":"_pattern_constant","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"hash_splat_nil","named":true},{"type":"hash_splat_parameter","named":true},{"type":"keyword_pattern","named":true}]}},"hash_splat_argument":{"type":"hash_splat_argument","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"_arg","named":true}]}},"hash_splat_nil":{"type":"hash_splat_nil","named":true,"fields":{}},"hash_splat_parameter":{"type":"hash_splat_parameter","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}}},"heredoc_body":{"type":"heredoc_body","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"escape_sequence","named":true},{"type":"heredoc_content","named":true},{"type":"heredoc_end","named":true},{"type":"interpolation","named":true}]}},"identifier":{"type":"identifier","named":true,"fields":{}},"if":{"type":"if","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else","named":true},{"type":"elsif","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]},"consequence":{"multiple":false,"required":false,"types":[{"type":"then","named":true}]}}},"if_guard":{"type":"if_guard","named":true,"fields":{"condition":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"if_modifier":{"type":"if_modifier","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"in":{"type":"in","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true}]}},"in_clause":{"type":"in_clause","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"then","named":true}]},"guard":{"multiple":false,"required":false,"types":[{"type":"if_guard","named":true},{"type":"unless_guard","named":true}]},"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern_top_expr_body","named":true}]}}},"interpolation":{"type":"interpolation","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_nonlocal_variable","named":true},{"type":"_statement","named":true},{"type":"empty_statement","named":true}]}},"keyword_parameter":{"type":"keyword_parameter","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"_arg","named":true}]}}},"keyword_pattern":{"type":"keyword_pattern","named":true,"fields":{"key":{"multiple":false,"required":true,"types":[{"type":"hash_key_symbol","named":true},{"type":"string","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"_pattern_expr","named":true}]}}},"lambda":{"type":"lambda","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"do_block","named":true}]},"parameters":{"multiple":false,"required":false,"types":[{"type":"lambda_parameters","named":true}]}}},"lambda_parameters":{"type":"lambda_parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"block_parameter","named":true},{"type":"destructured_parameter","named":true},{"type":"forward_parameter","named":true},{"type":"hash_splat_nil","named":true},{"type":"hash_splat_parameter","named":true},{"type":"identifier","named":true},{"type":"keyword_parameter","named":true},{"type":"optional_parameter","named":true},{"type":"splat_parameter","named":true}]}},"left_assignment_list":{"type":"left_assignment_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_lhs","named":true},{"type":"destructured_left_assignment","named":true},{"type":"rest_assignment","named":true}]}},"match_pattern":{"type":"match_pattern","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern_top_expr_body","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true}]}}},"method":{"type":"method","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"_arg","named":true},{"type":"body_statement","named":true},{"type":"rescue_modifier","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"_method_name","named":true}]},"parameters":{"multiple":false,"required":false,"types":[{"type":"method_parameters","named":true}]}}},"method_parameters":{"type":"method_parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"block_parameter","named":true},{"type":"destructured_parameter","named":true},{"type":"forward_parameter","named":true},{"type":"hash_splat_nil","named":true},{"type":"hash_splat_parameter","named":true},{"type":"identifier","named":true},{"type":"keyword_parameter","named":true},{"type":"optional_parameter","named":true},{"type":"splat_parameter","named":true}]}},"module":{"type":"module","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"body_statement","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"constant","named":true},{"type":"scope_resolution","named":true}]}}},"next":{"type":"next","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]}},"nil":{"type":"nil","named":true,"fields":{}},"operator":{"type":"operator","named":true,"fields":{}},"operator_assignment":{"type":"operator_assignment","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"_lhs","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true},{"type":"rescue_modifier","named":true}]}}},"optional_parameter":{"type":"optional_parameter","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true}]}}},"pair":{"type":"pair","named":true,"fields":{"key":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true},{"type":"hash_key_symbol","named":true},{"type":"string","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"_arg","named":true}]}}},"parenthesized_pattern":{"type":"parenthesized_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_pattern_expr","named":true}]}},"parenthesized_statements":{"type":"parenthesized_statements","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"empty_statement","named":true}]}},"pattern":{"type":"pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true},{"type":"splat_argument","named":true}]}},"program":{"type":"program","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"empty_statement","named":true},{"type":"uninterpreted","named":true}]}},"range":{"type":"range","named":true,"fields":{"begin":{"multiple":false,"required":false,"types":[{"type":"_arg","named":true},{"type":"_pattern_primitive","named":true}]},"end":{"multiple":false,"required":false,"types":[{"type":"_arg","named":true},{"type":"_pattern_primitive","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"rational":{"type":"rational","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"float","named":true},{"type":"integer","named":true}]}},"redo":{"type":"redo","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]}},"regex":{"type":"regex","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"interpolation","named":true},{"type":"string_content","named":true}]}},"rescue":{"type":"rescue","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"then","named":true}]},"exceptions":{"multiple":false,"required":false,"types":[{"type":"exceptions","named":true}]},"variable":{"multiple":false,"required":false,"types":[{"type":"exception_variable","named":true}]}}},"rescue_modifier":{"type":"rescue_modifier","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true},{"type":"_statement","named":true}]},"handler":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"rest_assignment":{"type":"rest_assignment","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"_lhs","named":true}]}},"retry":{"type":"retry","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]}},"return":{"type":"return","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]}},"right_assignment_list":{"type":"right_assignment_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_arg","named":true},{"type":"splat_argument","named":true}]}},"scope_resolution":{"type":"scope_resolution","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"constant","named":true}]},"scope":{"multiple":false,"required":false,"types":[{"type":"_pattern_constant","named":true},{"type":"_primary","named":true}]}}},"setter":{"type":"setter","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}}},"singleton_class":{"type":"singleton_class","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"body_statement","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true}]}}},"singleton_method":{"type":"singleton_method","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"_arg","named":true},{"type":"body_statement","named":true},{"type":"rescue_modifier","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"_method_name","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true},{"type":"_variable","named":true}]},"parameters":{"multiple":false,"required":false,"types":[{"type":"method_parameters","named":true}]}}},"splat_argument":{"type":"splat_argument","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"_arg","named":true}]}},"splat_parameter":{"type":"splat_parameter","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}}},"string":{"type":"string","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"interpolation","named":true},{"type":"string_content","named":true}]}},"string_array":{"type":"string_array","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"bare_string","named":true}]}},"subshell":{"type":"subshell","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"interpolation","named":true},{"type":"string_content","named":true}]}},"superclass":{"type":"superclass","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}},"symbol_array":{"type":"symbol_array","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"bare_symbol","named":true}]}},"test_pattern":{"type":"test_pattern","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern_top_expr_body","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"_arg","named":true}]}}},"then":{"type":"then","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_statement","named":true},{"type":"empty_statement","named":true}]}},"unary":{"type":"unary","named":true,"fields":{"operand":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true},{"type":"_simple_numeric","named":true},{"type":"parenthesized_statements","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"undef":{"type":"undef","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_method_name","named":true}]}},"unless":{"type":"unless","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else","named":true},{"type":"elsif","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]},"consequence":{"multiple":false,"required":false,"types":[{"type":"then","named":true}]}}},"unless_guard":{"type":"unless_guard","named":true,"fields":{"condition":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"unless_modifier":{"type":"unless_modifier","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"until":{"type":"until","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"do","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]}}},"until_modifier":{"type":"until_modifier","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"variable_reference_pattern":{"type":"variable_reference_pattern","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"_nonlocal_variable","named":true},{"type":"identifier","named":true}]}}},"when":{"type":"when","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"then","named":true}]},"pattern":{"multiple":true,"required":true,"types":[{"type":"pattern","named":true}]}}},"while":{"type":"while","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"do","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]}}},"while_modifier":{"type":"while_modifier","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"_statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"_expression","named":true}]}}},"yield":{"type":"yield","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]}},"character":{"type":"character","named":true},"class_variable":{"type":"class_variable","named":true},"comment":{"type":"comment","named":true},"encoding":{"type":"encoding","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"false":{"type":"false","named":true},"file":{"type":"file","named":true},"float":{"type":"float","named":true},"global_variable":{"type":"global_variable","named":true},"heredoc_beginning":{"type":"heredoc_beginning","named":true},"heredoc_content":{"type":"heredoc_content","named":true},"heredoc_end":{"type":"heredoc_end","named":true},"instance_variable":{"type":"instance_variable","named":true},"integer":{"type":"integer","named":true},"line":{"type":"line","named":true},"self":{"type":"self","named":true},"simple_symbol":{"type":"simple_symbol","named":true},"string_content":{"type":"string_content","named":true},"super":{"type":"super","named":true},"true":{"type":"true","named":true},"uninterpreted":{"type":"uninterpreted","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = rubyTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "constant"
  | "empty_statement"
  | "forward_argument"
  | "forward_parameter"
  | "hash_key_symbol"
  | "hash_splat_nil"
  | "identifier"
  | "nil"
  | "operator"
  | "character"
  | "class_variable"
  | "comment"
  | "encoding"
  | "escape_sequence"
  | "false"
  | "file"
  | "float"
  | "global_variable"
  | "heredoc_beginning"
  | "heredoc_content"
  | "heredoc_end"
  | "instance_variable"
  | "integer"
  | "line"
  | "self"
  | "simple_symbol"
  | "string_content"
  | "super"
  | "true"
  | "uninterpreted"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `_arg`: `class_variable`, `global_variable`, `instance_variable`, `constant`, `identifier`, `self`, … */
  export type Arg =
    | Kind.Primary
    | "assignment"
    | "binary"
    | "conditional"
    | "operator_assignment"
    | "range"
    | "unary";
  /** `_call_operator`:  */
  export type CallOperator = never;
  /** `_expression`: `class_variable`, `global_variable`, `instance_variable`, `constant`, `identifier`, `self`, … */
  export type Expression =
    | Kind.Arg
    | "assignment"
    | "binary"
    | "break"
    | "call"
    | "match_pattern"
    | "next"
    | "operator_assignment"
    | "return"
    | "test_pattern"
    | "unary"
    | "yield";
  /** `_lhs`: `class_variable`, `global_variable`, `instance_variable`, `constant`, `identifier`, `self`, … */
  export type Lhs =
    | Kind.Variable
    | "call"
    | "element_reference"
    | "false"
    | "nil"
    | "scope_resolution"
    | "true";
  /** `_method_name`: `class_variable`, `global_variable`, `instance_variable`, `constant`, `delimited_symbol`, `identifier`, … */
  export type MethodName =
    | Kind.NonlocalVariable
    | "constant"
    | "delimited_symbol"
    | "identifier"
    | "operator"
    | "setter"
    | "simple_symbol";
  /** `_nonlocal_variable`: `class_variable`, `global_variable`, `instance_variable` */
  export type NonlocalVariable = "class_variable" | "global_variable" | "instance_variable";
  /** `_pattern_constant`: `constant`, `scope_resolution` */
  export type PatternConstant = "constant" | "scope_resolution";
  /** `_pattern_expr`: `constant`, `scope_resolution`, `complex`, `float`, `integer`, `rational`, … */
  export type PatternExpr = Kind.PatternExprBasic | "alternative_pattern" | "as_pattern";
  /** `_pattern_expr_basic`: `constant`, `scope_resolution`, `complex`, `float`, `integer`, `rational`, … */
  export type PatternExprBasic =
    | Kind.PatternConstant
    | Kind.PatternPrimitive
    | "array_pattern"
    | "expression_reference_pattern"
    | "find_pattern"
    | "hash_pattern"
    | "identifier"
    | "parenthesized_pattern"
    | "range"
    | "variable_reference_pattern";
  /** `_pattern_primitive`: `complex`, `float`, `integer`, `rational`, `delimited_symbol`, `encoding`, … */
  export type PatternPrimitive =
    | Kind.SimpleNumeric
    | "delimited_symbol"
    | "encoding"
    | "false"
    | "file"
    | "heredoc_beginning"
    | "lambda"
    | "line"
    | "nil"
    | "regex"
    | "self"
    | "simple_symbol"
    | "string"
    | "string_array"
    | "subshell"
    | "symbol_array"
    | "true"
    | "unary";
  /** `_pattern_top_expr_body`: `constant`, `scope_resolution`, `complex`, `float`, `integer`, `rational`, … */
  export type PatternTopExprBody =
    | Kind.PatternExpr
    | "array_pattern"
    | "find_pattern"
    | "hash_pattern";
  /** `_primary`: `class_variable`, `global_variable`, `instance_variable`, `constant`, `identifier`, `self`, … */
  export type Primary =
    | Kind.Lhs
    | Kind.SimpleNumeric
    | "array"
    | "begin"
    | "break"
    | "call"
    | "case"
    | "case_match"
    | "chained_string"
    | "character"
    | "class"
    | "delimited_symbol"
    | "for"
    | "hash"
    | "heredoc_beginning"
    | "if"
    | "lambda"
    | "method"
    | "module"
    | "next"
    | "parenthesized_statements"
    | "redo"
    | "regex"
    | "retry"
    | "return"
    | "simple_symbol"
    | "singleton_class"
    | "singleton_method"
    | "string"
    | "string_array"
    | "subshell"
    | "symbol_array"
    | "unary"
    | "unless"
    | "until"
    | "while"
    | "yield";
  /** `_simple_numeric`: `complex`, `float`, `integer`, `rational` */
  export type SimpleNumeric = "complex" | "float" | "integer" | "rational";
  /** `_statement`: `class_variable`, `global_variable`, `instance_variable`, `constant`, `identifier`, `self`, … */
  export type Statement =
    | Kind.Expression
    | "alias"
    | "begin_block"
    | "end_block"
    | "if_modifier"
    | "rescue_modifier"
    | "undef"
    | "unless_modifier"
    | "until_modifier"
    | "while_modifier";
  /** `_variable`: `class_variable`, `global_variable`, `instance_variable`, `constant`, `identifier`, `self`, … */
  export type Variable = Kind.NonlocalVariable | "constant" | "identifier" | "self" | "super";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.alias()`: a `alias`.
   *
   * ```text
   * alias ‹name› ‹alias›
   * ```
   */
  export interface Alias {
    /** `_method_name` */
    alias: Child<Kind.MethodName> | Leaf | string;
    /** `_method_name` */
    name: Child<Kind.MethodName> | Leaf | string;
  }
  /**
   * The input of `b.alternativePattern()`: a `alternative_pattern`.
   *
   * ```text
   * ‹alternatives› | ‹alternatives›…
   * ```
   */
  export interface AlternativePattern {
    /** `_pattern_expr_basic` */
    alternatives: Many<Child<Kind.PatternExprBasic> | Leaf | string>;
  }
  /**
   * The input of `b.argumentList()`: a `argument_list`.
   *
   * ```text
   * ( [(splat_argument | hash_splat_argument | forward_argument | block_argument | pair) [, (splat_argument | hash_splat_argument | forward_arg…
   * ```
   */
  export interface ArgumentList {
    /** The children, in order. Each is one of `_expression`, `block_argument`, `forward_argument`, `hash_splat_argument`, `pair`, `splat_argument` */
    children?: (
      | Child<
          | Kind.Expression
          | "block_argument"
          | "forward_argument"
          | "hash_splat_argument"
          | "pair"
          | "splat_argument"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.array()`: a `array`.
   *
   * ```text
   * [ [(splat_argument | hash_splat_argument | forward_argument | block_argument | pair) [, (splat_argument | hash_splat_argument | forward_arg…
   * ```
   */
  export interface Array {
    /** The children, in order. Each is one of `_expression`, `block_argument`, `forward_argument`, `hash_splat_argument`, `pair`, `splat_argument` */
    children?: (
      | Child<
          | Kind.Expression
          | "block_argument"
          | "forward_argument"
          | "hash_splat_argument"
          | "pair"
          | "splat_argument"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.arrayPattern()`: a `array_pattern`.
   *
   * ```text
   * ([ [splat_parameter | , (splat_parameter | , (splat_parameter | , | splat_parameter [,…]) | splat_parameter [,…]) | splat_parameter [,…]] ]…
   * ```
   */
  export interface ArrayPattern {
    /** `_pattern_constant` */
    class?: Child<Kind.PatternConstant> | Leaf | string;
    /** The children, in order. Each is one of `_pattern_expr`, `splat_parameter` */
    children?: (Child<Kind.PatternExpr | "splat_parameter"> | Leaf | string)[];
  }
  /**
   * The input of `b.asPattern()`: a `as_pattern`.
   *
   * ```text
   * ‹value› => ‹name›
   * ```
   */
  export interface AsPattern {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `_pattern_expr` */
    value: Child<Kind.PatternExpr> | Leaf | string;
  }
  /**
   * The input of `b.assignment()`: a `assignment`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   */
  export interface Assignment {
    /** One of `_lhs`, `left_assignment_list` */
    left: Child<Kind.Lhs | "left_assignment_list"> | Leaf | string;
    /** One of `_expression`, `rescue_modifier`, `right_assignment_list`, `splat_argument` */
    right:
      | Child<Kind.Expression | "rescue_modifier" | "right_assignment_list" | "splat_argument">
      | Leaf
      | string;
  }
  /**
   * The input of `b.bareString()`: a `bare_string`.
   *
   * ```text
   * (interpolation | escape_sequence)…
   * ```
   */
  export interface BareString {
    /** The children, in order. Each is one of `escape_sequence`, `interpolation`, `string_content` */
    children: (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.bareSymbol()`: a `bare_symbol`.
   *
   * ```text
   * (interpolation | escape_sequence)…
   * ```
   */
  export interface BareSymbol {
    /** The children, in order. Each is one of `escape_sequence`, `interpolation`, `string_content` */
    children: (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.begin()`: a `begin`.
   *
   * ```text
   * begin [;] [(; | empty_statement)… [(rescue | else | ensure)…] | [(; | empty_statement)…] (rescue | else | ensure)…] end
   * ```
   */
  export interface Begin {
    /** The children, in order. Each is one of `_statement`, `else`, `empty_statement`, `ensure`, `rescue` */
    children?: (
      | Child<Kind.Statement | "else" | "empty_statement" | "ensure" | "rescue">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.beginBlock()`: a `begin_block`.
   *
   * ```text
   * BEGIN { [(; | empty_statement)…] }
   * ```
   */
  export interface BeginBlock {
    /** The children, in order. Each is one of `_statement`, `empty_statement` */
    children?: (Child<Kind.Statement | "empty_statement"> | Leaf | string)[];
  }
  /**
   * The input of `b.binary()`: a `binary`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface Binary {
    /** One of `_expression`, `_simple_numeric` */
    left: Child<Kind.Expression | Kind.SimpleNumeric> | Leaf | string;
    /** `!=`, `!~`, `%`, `&`, `&&`, `*`, … */
    operator:
      | "!="
      | "!~"
      | "%"
      | "&"
      | "&&"
      | "*"
      | "**"
      | "+"
      | "-"
      | "/"
      | "<"
      | "<<"
      | "<="
      | "<=>"
      | "=="
      | "==="
      | "=~"
      | ">"
      | ">="
      | ">>"
      | "^"
      | "and"
      | "or"
      | "|"
      | "||";
    /** `_expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.block()`: a `block`.
   *
   * ```text
   * { [‹parameters›] [‹body›] }
   * ```
   */
  export interface Block {
    /** `block_body` */
    body?: Child<"block_body">;
    /** `block_parameters` */
    parameters?: Child<"block_parameters">;
  }
  /**
   * The input of `b.blockArgument()`: a `block_argument`.
   *
   * ```text
   * &
   * ```
   */
  export interface BlockArgument {
    /** The children, in order. Each is `_arg` */
    children?: (Child<Kind.Arg> | Leaf | string)[];
  }
  /**
   * The input of `b.blockBody()`: a `block_body`.
   *
   * ```text
   * (; | empty_statement)…
   * ```
   */
  export interface BlockBody {
    /** The children, in order. Each is one of `_statement`, `empty_statement` */
    children: (Child<Kind.Statement | "empty_statement"> | Leaf | string)[];
  }
  /**
   * The input of `b.blockParameter()`: a `block_parameter`.
   *
   * ```text
   * & [‹name›]
   * ```
   */
  export interface BlockParameter {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
  }
  /**
   * The input of `b.blockParameters()`: a `block_parameters`.
   *
   * ```text
   * | [((identifier | splat_parameter | hash_splat_parameter | hash_splat_nil | forward_parameter | block_parameter | keyword_parameter | optio…
   * ```
   */
  export interface BlockParameters {
    /** `identifier` */
    locals?: Many<Child<"identifier"> | Leaf | string>;
    /** The children, in order. Each is one of `block_parameter`, `destructured_parameter`, `forward_parameter`, `hash_splat_nil`, `hash_splat_parameter`, `identifier`, … */
    children?: (
      | Child<
          | "block_parameter"
          | "destructured_parameter"
          | "forward_parameter"
          | "hash_splat_nil"
          | "hash_splat_parameter"
          | "identifier"
          | "keyword_parameter"
          | "optional_parameter"
          | "splat_parameter"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.bodyStatement()`: a `body_statement`.
   *
   * ```text
   * ((; | empty_statement)… [(rescue | else | ensure)…] | [(; | empty_statement)…] (rescue | else | ensure)…)
   * ```
   */
  export interface BodyStatement {
    /** The children, in order. Each is one of `_statement`, `else`, `empty_statement`, `ensure`, `rescue` */
    children: (
      | Child<Kind.Statement | "else" | "empty_statement" | "ensure" | "rescue">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.break()`: a `break`.
   *
   * ```text
   * break [argument_list]
   * ```
   */
  export interface Break {
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
  }
  /**
   * The input of `b.call()`: a `call`.
   *
   * ```text
   * (((‹receiver› ‹operator› ‹method› | ‹method›) | ‹receiver› ‹operator›) ‹arguments› | ((‹receiver› ‹operator› ‹method› | ‹method›) | ‹receiv…
   * ```
   */
  export interface Call {
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list">;
    /** One of `block`, `do_block` */
    block?: Child<"block" | "do_block">;
    /** One of `_variable`, `operator` */
    method?: Child<Kind.Variable | "operator"> | Leaf | string;
    /** `_call_operator` */
    operator?: Child<Kind.CallOperator>;
    /** `_primary` */
    receiver?: Child<Kind.Primary> | Leaf | string;
  }
  /**
   * The input of `b.case()`: a `case`.
   *
   * ```text
   * case [‹value›] [;] [when…] [else] end
   * ```
   */
  export interface Case {
    /** `_statement` */
    value?: Child<Kind.Statement> | Leaf | string;
    /** The children, in order. Each is one of `else`, `when` */
    children?: Child<"else" | "when">[];
  }
  /**
   * The input of `b.caseMatch()`: a `case_match`.
   *
   * ```text
   * case ‹value› [;] ‹clauses›… [‹else›] end
   * ```
   */
  export interface CaseMatch {
    /** `in_clause` */
    clauses: Many<Child<"in_clause">>;
    /** `else` */
    else?: Child<"else">;
    /** `_statement` */
    value: Child<Kind.Statement> | Leaf | string;
  }
  /**
   * The input of `b.chainedString()`: a `chained_string`.
   *
   * ```text
   * string string…
   * ```
   */
  export interface ChainedString {
    /** The children, in order. Each is `string` */
    children: Child<"string">[];
  }
  /**
   * The input of `b.class()`: a `class`.
   *
   * ```text
   * class ‹name› (‹superclass› ; | [;]) [‹body›] end
   * ```
   */
  export interface Class {
    /** `body_statement` */
    body?: Child<"body_statement">;
    /** One of `constant`, `scope_resolution` */
    name: Child<"constant" | "scope_resolution"> | Leaf | string;
    /** `superclass` */
    superclass?: Child<"superclass">;
  }
  /**
   * The input of `b.complex()`: a `complex`.
   *
   * ```text
   * ((integer | float) i | rational ri)
   * ```
   */
  export interface Complex {
    /** The children, in order. Each is one of `float`, `integer`, `rational` */
    children: (Child<"float" | "integer" | "rational"> | Leaf | string)[];
    /** Prints the `i` keyword. */
    i?: boolean;
  }
  /**
   * The input of `b.conditional()`: a `conditional`.
   *
   * ```text
   * ‹condition› ? ‹consequence› : ‹alternative›
   * ```
   */
  export interface Conditional {
    /** `_arg` */
    alternative: Child<Kind.Arg> | Leaf | string;
    /** `_arg` */
    condition: Child<Kind.Arg> | Leaf | string;
    /** `_arg` */
    consequence: Child<Kind.Arg> | Leaf | string;
  }
  /**
   * The input of `b.delimitedSymbol()`: a `delimited_symbol`.
   *
   * ```text
   * :" [(interpolation | escape_sequence)…] "
   * ```
   */
  export interface DelimitedSymbol {
    /** The children, in order. Each is one of `escape_sequence`, `interpolation`, `string_content` */
    children?: (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.destructuredLeftAssignment()`: a `destructured_left_assignment`.
   *
   * ```text
   * ( (rest_assignment | destructured_left_assignment) [, (rest_assignment | destructured_left_assignment)…] [,] )
   * ```
   */
  export interface DestructuredLeftAssignment {
    /** The children, in order. Each is one of `_lhs`, `destructured_left_assignment`, `rest_assignment` */
    children: (
      | Child<Kind.Lhs | "destructured_left_assignment" | "rest_assignment">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.destructuredParameter()`: a `destructured_parameter`.
   *
   * ```text
   * parameters
   * ```
   */
  export interface DestructuredParameter {
    /** The children, in order. Each is one of `block_parameter`, `destructured_parameter`, `forward_parameter`, `hash_splat_nil`, `hash_splat_parameter`, `identifier`, … */
    children?: (
      | Child<
          | "block_parameter"
          | "destructured_parameter"
          | "forward_parameter"
          | "hash_splat_nil"
          | "hash_splat_parameter"
          | "identifier"
          | "keyword_parameter"
          | "optional_parameter"
          | "splat_parameter"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.do()`: a `do`.
   *
   * ```text
   * (do | ;) [(; | empty_statement)…] end
   * ```
   */
  export interface Do {
    /** The children, in order. Each is one of `_statement`, `empty_statement` */
    children?: (Child<Kind.Statement | "empty_statement"> | Leaf | string)[];
    /** Prints the `do` keyword. */
    do?: boolean;
  }
  /**
   * The input of `b.doBlock()`: a `do_block`.
   *
   * ```text
   * do [;] [‹parameters› [;]] [‹body›] end
   * ```
   */
  export interface DoBlock {
    /** `body_statement` */
    body?: Child<"body_statement">;
    /** `block_parameters` */
    parameters?: Child<"block_parameters">;
  }
  /**
   * The input of `b.elementReference()`: a `element_reference`.
   *
   * ```text
   * ‹object› [ [(splat_argument | hash_splat_argument | forward_argument | block_argument | pair) [, (splat_argument | hash_splat_argument | fo…
   * ```
   */
  export interface ElementReference {
    /** One of `block`, `do_block` */
    block?: Child<"block" | "do_block">;
    /** `_primary` */
    object: Child<Kind.Primary> | Leaf | string;
    /** The children, in order. Each is one of `_expression`, `block_argument`, `forward_argument`, `hash_splat_argument`, `pair`, `splat_argument` */
    children?: (
      | Child<
          | Kind.Expression
          | "block_argument"
          | "forward_argument"
          | "hash_splat_argument"
          | "pair"
          | "splat_argument"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.else()`: a `else`.
   *
   * ```text
   * else [;] [(; | empty_statement)…]
   * ```
   */
  export interface Else {
    /** The children, in order. Each is one of `_statement`, `empty_statement` */
    children?: (Child<Kind.Statement | "empty_statement"> | Leaf | string)[];
  }
  /**
   * The input of `b.elsif()`: a `elsif`.
   *
   * ```text
   * elsif ‹condition› (; | ‹consequence›) [‹alternative›]
   * ```
   */
  export interface Elsif {
    /** One of `else`, `elsif` */
    alternative?: Child<"else" | "elsif">;
    /** `_statement` */
    condition: Child<Kind.Statement> | Leaf | string;
    /** `then` */
    consequence?: Child<"then">;
  }
  /**
   * The input of `b.endBlock()`: a `end_block`.
   *
   * ```text
   * END { [(; | empty_statement)…] }
   * ```
   */
  export interface EndBlock {
    /** The children, in order. Each is one of `_statement`, `empty_statement` */
    children?: (Child<Kind.Statement | "empty_statement"> | Leaf | string)[];
  }
  /**
   * The input of `b.ensure()`: a `ensure`.
   *
   * ```text
   * ensure [(; | empty_statement)…]
   * ```
   */
  export interface Ensure {
    /** The children, in order. Each is one of `_statement`, `empty_statement` */
    children?: (Child<Kind.Statement | "empty_statement"> | Leaf | string)[];
  }
  /**
   * The input of `b.exceptionVariable()`: a `exception_variable`.
   *
   * ```text
   * =>
   * ```
   */
  export interface ExceptionVariable {
    /** The children, in order. Each is `_lhs` */
    children: (Child<Kind.Lhs> | Leaf | string)[];
  }
  /**
   * The input of `b.exceptions()`: a `exceptions`.
   *
   * ```text
   * splat_argument [, splat_argument…]
   * ```
   */
  export interface Exceptions {
    /** The children, in order. Each is one of `_arg`, `splat_argument` */
    children: (Child<Kind.Arg | "splat_argument"> | Leaf | string)[];
  }
  /**
   * The input of `b.expressionReferencePattern()`: a `expression_reference_pattern`.
   *
   * ```text
   * ^ ( ‹value› )
   * ```
   */
  export interface ExpressionReferencePattern {
    /** `_expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.findPattern()`: a `find_pattern`.
   *
   * ```text
   * ([ splat_parameter ,… , splat_parameter ] | ‹class› [ splat_parameter ,… , splat_parameter ] | ‹class› ( splat_parameter ,… , splat_paramet…
   * ```
   */
  export interface FindPattern {
    /** `_pattern_constant` */
    class?: Child<Kind.PatternConstant> | Leaf | string;
    /** The children, in order. Each is one of `_pattern_expr`, `splat_parameter` */
    children: (Child<Kind.PatternExpr | "splat_parameter"> | Leaf | string)[];
  }
  /**
   * The input of `b.for()`: a `for`.
   *
   * ```text
   * for ‹pattern› ‹value› ‹body›
   * ```
   */
  export interface For {
    /** `do` */
    body: Child<"do">;
    /** One of `_lhs`, `left_assignment_list` */
    pattern: Child<Kind.Lhs | "left_assignment_list"> | Leaf | string;
    /** `in` */
    value: Child<"in">;
  }
  /**
   * The input of `b.hash()`: a `hash`.
   *
   * ```text
   * { [(pair | hash_splat_argument) [, (pair | hash_splat_argument)…] [,]] }
   * ```
   */
  export interface Hash {
    /** The children, in order. Each is one of `hash_splat_argument`, `pair` */
    children?: Child<"hash_splat_argument" | "pair">[];
  }
  /**
   * The input of `b.hashPattern()`: a `hash_pattern`.
   *
   * ```text
   * ({ [keyword_pattern [, keyword_pattern…] [,] | keyword_pattern [, keyword_pattern…] , (hash_splat_parameter | hash_splat_nil) | (hash_splat…
   * ```
   */
  export interface HashPattern {
    /** `_pattern_constant` */
    class?: Child<Kind.PatternConstant> | Leaf | string;
    /** The children, in order. Each is one of `hash_splat_nil`, `hash_splat_parameter`, `keyword_pattern` */
    children?: (
      | Child<"hash_splat_nil" | "hash_splat_parameter" | "keyword_pattern">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.hashSplatArgument()`: a `hash_splat_argument`.
   *
   * ```text
   * **
   * ```
   */
  export interface HashSplatArgument {
    /** The children, in order. Each is `_arg` */
    children?: (Child<Kind.Arg> | Leaf | string)[];
  }
  /**
   * The input of `b.hashSplatParameter()`: a `hash_splat_parameter`.
   *
   * ```text
   * ** [‹name›]
   * ```
   */
  export interface HashSplatParameter {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
  }
  /**
   * The input of `b.heredocBody()`: a `heredoc_body`.
   *
   * ```text
   * [(interpolation | escape_sequence)…]
   * ```
   */
  export interface HeredocBody {
    /** The children, in order. Each is one of `escape_sequence`, `heredoc_content`, `heredoc_end`, `interpolation` */
    children: (
      | Child<"escape_sequence" | "heredoc_content" | "heredoc_end" | "interpolation">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.if()`: a `if`.
   *
   * ```text
   * if ‹condition› (; | ‹consequence›) [‹alternative›] end
   * ```
   */
  export interface If {
    /** One of `else`, `elsif` */
    alternative?: Child<"else" | "elsif">;
    /** `_statement` */
    condition: Child<Kind.Statement> | Leaf | string;
    /** `then` */
    consequence?: Child<"then">;
  }
  /**
   * The input of `b.ifGuard()`: a `if_guard`.
   *
   * ```text
   * if ‹condition›
   * ```
   */
  export interface IfGuard {
    /** `_expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.ifModifier()`: a `if_modifier`.
   *
   * ```text
   * ‹body› if ‹condition›
   * ```
   */
  export interface IfModifier {
    /** `_statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `_expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /** The input of `b.in()`: a `in`. */
  export interface In {
    /** The children, in order. Each is `_arg` */
    children: (Child<Kind.Arg> | Leaf | string)[];
  }
  /**
   * The input of `b.inClause()`: a `in_clause`.
   *
   * ```text
   * in ‹pattern› [‹guard›] (; | ‹body›)
   * ```
   */
  export interface InClause {
    /** `then` */
    body?: Child<"then">;
    /** One of `if_guard`, `unless_guard` */
    guard?: Child<"if_guard" | "unless_guard">;
    /** `_pattern_top_expr_body` */
    pattern: Child<Kind.PatternTopExprBody> | Leaf | string;
  }
  /**
   * The input of `b.interpolation()`: a `interpolation`.
   *
   * ```text
   * #{ [(; | empty_statement)…] }
   * ```
   */
  export interface Interpolation {
    /** The children, in order. Each is one of `_nonlocal_variable`, `_statement`, `empty_statement` */
    children?: (
      | Child<Kind.NonlocalVariable | Kind.Statement | "empty_statement">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.keywordParameter()`: a `keyword_parameter`.
   *
   * ```text
   * ‹name› : [‹value›]
   * ```
   */
  export interface KeywordParameter {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `_arg` */
    value?: Child<Kind.Arg> | Leaf | string;
  }
  /**
   * The input of `b.keywordPattern()`: a `keyword_pattern`.
   *
   * ```text
   * ‹key› : [‹value›]
   * ```
   */
  export interface KeywordPattern {
    /** One of `hash_key_symbol`, `string` */
    key: Child<"hash_key_symbol" | "string"> | Leaf | string;
    /** `_pattern_expr` */
    value?: Child<Kind.PatternExpr> | Leaf | string;
  }
  /**
   * The input of `b.lambda()`: a `lambda`.
   *
   * ```text
   * -> [‹parameters›] ‹body›
   * ```
   */
  export interface Lambda {
    /** One of `block`, `do_block` */
    body: Child<"block" | "do_block">;
    /** `lambda_parameters` */
    parameters?: Child<"lambda_parameters">;
  }
  /**
   * The input of `b.lambdaParameters()`: a `lambda_parameters`.
   *
   * ```text
   * parameters
   * ```
   */
  export interface LambdaParameters {
    /** The children, in order. Each is one of `block_parameter`, `destructured_parameter`, `forward_parameter`, `hash_splat_nil`, `hash_splat_parameter`, `identifier`, … */
    children?: (
      | Child<
          | "block_parameter"
          | "destructured_parameter"
          | "forward_parameter"
          | "hash_splat_nil"
          | "hash_splat_parameter"
          | "identifier"
          | "keyword_parameter"
          | "optional_parameter"
          | "splat_parameter"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.leftAssignmentList()`: a `left_assignment_list`.
   *
   * ```text
   * (rest_assignment | destructured_left_assignment) [, (rest_assignment | destructured_left_assignment)…] [,]
   * ```
   */
  export interface LeftAssignmentList {
    /** The children, in order. Each is one of `_lhs`, `destructured_left_assignment`, `rest_assignment` */
    children: (
      | Child<Kind.Lhs | "destructured_left_assignment" | "rest_assignment">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.matchPattern()`: a `match_pattern`.
   *
   * ```text
   * ‹value› => ‹pattern›
   * ```
   */
  export interface MatchPattern {
    /** `_pattern_top_expr_body` */
    pattern: Child<Kind.PatternTopExprBody> | Leaf | string;
    /** `_arg` */
    value: Child<Kind.Arg> | Leaf | string;
  }
  /**
   * The input of `b.method()`: a `method`.
   *
   * ```text
   * def ‹name› (= ‹body› | ‹parameters› ([;] [‹body›] end | = ‹body›) | [‹parameters›] ; [‹body›] end)
   * ```
   */
  export interface Method {
    /** One of `_arg`, `body_statement`, `rescue_modifier` */
    body?: Child<Kind.Arg | "body_statement" | "rescue_modifier"> | Leaf | string;
    /** `_method_name` */
    name: Child<Kind.MethodName> | Leaf | string;
    /** `method_parameters` */
    parameters?: Child<"method_parameters">;
    /** Prints the `end` keyword. */
    end?: boolean;
  }
  /**
   * The input of `b.methodParameters()`: a `method_parameters`.
   *
   * ```text
   * parameters
   * ```
   */
  export interface MethodParameters {
    /** The children, in order. Each is one of `block_parameter`, `destructured_parameter`, `forward_parameter`, `hash_splat_nil`, `hash_splat_parameter`, `identifier`, … */
    children?: (
      | Child<
          | "block_parameter"
          | "destructured_parameter"
          | "forward_parameter"
          | "hash_splat_nil"
          | "hash_splat_parameter"
          | "identifier"
          | "keyword_parameter"
          | "optional_parameter"
          | "splat_parameter"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.module()`: a `module`.
   *
   * ```text
   * module ‹name› [;] [‹body›] end
   * ```
   */
  export interface Module {
    /** `body_statement` */
    body?: Child<"body_statement">;
    /** One of `constant`, `scope_resolution` */
    name: Child<"constant" | "scope_resolution"> | Leaf | string;
  }
  /**
   * The input of `b.next()`: a `next`.
   *
   * ```text
   * next [argument_list]
   * ```
   */
  export interface Next {
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
  }
  /**
   * The input of `b.operatorAssignment()`: a `operator_assignment`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface OperatorAssignment {
    /** `_lhs` */
    left: Child<Kind.Lhs> | Leaf | string;
    /** `%=`, `&&=`, `&=`, `**=`, `*=`, `+=`, … */
    operator:
      | "%="
      | "&&="
      | "&="
      | "**="
      | "*="
      | "+="
      | "-="
      | "/="
      | "<<="
      | ">>="
      | "^="
      | "|="
      | "||=";
    /** One of `_expression`, `rescue_modifier` */
    right: Child<Kind.Expression | "rescue_modifier"> | Leaf | string;
  }
  /**
   * The input of `b.optionalParameter()`: a `optional_parameter`.
   *
   * ```text
   * ‹name› = ‹value›
   * ```
   */
  export interface OptionalParameter {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `_arg` */
    value: Child<Kind.Arg> | Leaf | string;
  }
  /**
   * The input of `b.pair()`: a `pair`.
   *
   * ```text
   * (‹key› => ‹value› | ‹key› : ‹value› | ‹key› : [‹value›])
   * ```
   */
  export interface Pair {
    /** One of `_arg`, `hash_key_symbol`, `string` */
    key: Child<Kind.Arg | "hash_key_symbol" | "string"> | Leaf | string;
    /** `_arg` */
    value?: Child<Kind.Arg> | Leaf | string;
  }
  /**
   * The input of `b.parenthesizedPattern()`: a `parenthesized_pattern`.
   *
   * ```text
   * ( )
   * ```
   */
  export interface ParenthesizedPattern {
    /** The children, in order. Each is `_pattern_expr` */
    children: (Child<Kind.PatternExpr> | Leaf | string)[];
  }
  /**
   * The input of `b.parenthesizedStatements()`: a `parenthesized_statements`.
   *
   * ```text
   * ( [(; | empty_statement)…] )
   * ```
   */
  export interface ParenthesizedStatements {
    /** The children, in order. Each is one of `_statement`, `empty_statement` */
    children?: (Child<Kind.Statement | "empty_statement"> | Leaf | string)[];
  }
  /**
   * The input of `b.pattern()`: a `pattern`.
   *
   * ```text
   * splat_argument
   * ```
   */
  export interface Pattern {
    /** The children, in order. Each is one of `_arg`, `splat_argument` */
    children: (Child<Kind.Arg | "splat_argument"> | Leaf | string)[];
  }
  /**
   * The input of `b.program()`: a `program`.
   *
   * ```text
   * [(; | empty_statement)…] [‹text› uninterpreted]
   * ```
   */
  export interface Program {
    /** The children, in order. Each is one of `_statement`, `empty_statement`, `uninterpreted` */
    children?: (Child<Kind.Statement | "empty_statement" | "uninterpreted"> | Leaf | string)[];
  }
  /**
   * The input of `b.range()`: a `range`.
   *
   * ```text
   * (‹begin› ‹operator› ‹end› | ‹operator› ‹end› | ‹begin› ‹operator›)
   * ```
   */
  export interface Range {
    /** One of `_arg`, `_pattern_primitive` */
    begin?: Child<Kind.Arg | Kind.PatternPrimitive> | Leaf | string;
    /** One of `_arg`, `_pattern_primitive` */
    end?: Child<Kind.Arg | Kind.PatternPrimitive> | Leaf | string;
    /** `..`, `...` */
    operator: ".." | "...";
  }
  /**
   * The input of `b.rational()`: a `rational`.
   *
   * ```text
   * (integer | float) r
   * ```
   */
  export interface Rational {
    /** The children, in order. Each is one of `float`, `integer` */
    children: (Child<"float" | "integer"> | Leaf | string)[];
  }
  /**
   * The input of `b.redo()`: a `redo`.
   *
   * ```text
   * redo [argument_list]
   * ```
   */
  export interface Redo {
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
  }
  /**
   * The input of `b.regex()`: a `regex`.
   *
   * ```text
   * / [(interpolation | escape_sequence)…] /
   * ```
   */
  export interface Regex {
    /** The children, in order. Each is one of `escape_sequence`, `interpolation`, `string_content` */
    children?: (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.rescue()`: a `rescue`.
   *
   * ```text
   * rescue [‹exceptions›] [‹variable›] (; | ‹body›)
   * ```
   */
  export interface Rescue {
    /** `then` */
    body?: Child<"then">;
    /** `exceptions` */
    exceptions?: Child<"exceptions">;
    /** `exception_variable` */
    variable?: Child<"exception_variable">;
  }
  /**
   * The input of `b.rescueModifier()`: a `rescue_modifier`.
   *
   * ```text
   * ‹body› rescue ‹handler›
   * ```
   */
  export interface RescueModifier {
    /** One of `_arg`, `_statement` */
    body: Child<Kind.Arg | Kind.Statement> | Leaf | string;
    /** `_expression` */
    handler: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.restAssignment()`: a `rest_assignment`.
   *
   * ```text
   * *
   * ```
   */
  export interface RestAssignment {
    /** The children, in order. Each is `_lhs` */
    children?: (Child<Kind.Lhs> | Leaf | string)[];
  }
  /**
   * The input of `b.retry()`: a `retry`.
   *
   * ```text
   * retry [argument_list]
   * ```
   */
  export interface Retry {
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
  }
  /**
   * The input of `b.return()`: a `return`.
   *
   * ```text
   * return [argument_list]
   * ```
   */
  export interface Return {
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
  }
  /**
   * The input of `b.rightAssignmentList()`: a `right_assignment_list`.
   *
   * ```text
   * splat_argument [, splat_argument…]
   * ```
   */
  export interface RightAssignmentList {
    /** The children, in order. Each is one of `_arg`, `splat_argument` */
    children: (Child<Kind.Arg | "splat_argument"> | Leaf | string)[];
  }
  /**
   * The input of `b.scopeResolution()`: a `scope_resolution`.
   *
   * ```text
   * (:: | ‹scope› ::) ‹name›
   * ```
   */
  export interface ScopeResolution {
    /** `constant` */
    name: Child<"constant"> | Leaf | string;
    /** One of `_pattern_constant`, `_primary` */
    scope?: Child<Kind.PatternConstant | Kind.Primary> | Leaf | string;
  }
  /**
   * The input of `b.setter()`: a `setter`.
   *
   * ```text
   * ‹name› =
   * ```
   */
  export interface Setter {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
  }
  /**
   * The input of `b.singletonClass()`: a `singleton_class`.
   *
   * ```text
   * class << ‹value› ; [‹body›] end
   * ```
   */
  export interface SingletonClass {
    /** `body_statement` */
    body?: Child<"body_statement">;
    /** `_arg` */
    value: Child<Kind.Arg> | Leaf | string;
  }
  /**
   * The input of `b.singletonMethod()`: a `singleton_method`.
   *
   * ```text
   * def (‹object› | ( ‹object› )) (. | ::) ‹name› (= ‹body› | ‹parameters› ([;] [‹body›] end | = ‹body›) | [‹parameters›] ; [‹body›] end)
   * ```
   */
  export interface SingletonMethod {
    /** One of `_arg`, `body_statement`, `rescue_modifier` */
    body?: Child<Kind.Arg | "body_statement" | "rescue_modifier"> | Leaf | string;
    /** `_method_name` */
    name: Child<Kind.MethodName> | Leaf | string;
    /** One of `_arg`, `_variable` */
    object: Child<Kind.Arg | Kind.Variable> | Leaf | string;
    /** `method_parameters` */
    parameters?: Child<"method_parameters">;
    /** Prints the `end` keyword. */
    end?: boolean;
  }
  /**
   * The input of `b.splatArgument()`: a `splat_argument`.
   *
   * ```text
   * *
   * ```
   */
  export interface SplatArgument {
    /** The children, in order. Each is `_arg` */
    children?: (Child<Kind.Arg> | Leaf | string)[];
  }
  /**
   * The input of `b.splatParameter()`: a `splat_parameter`.
   *
   * ```text
   * * [‹name›]
   * ```
   */
  export interface SplatParameter {
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
  }
  /**
   * The input of `b.string()`: a `string`.
   *
   * ```text
   * " [(interpolation | escape_sequence)…] "
   * ```
   */
  export interface String {
    /** The children, in order. Each is one of `escape_sequence`, `interpolation`, `string_content` */
    children?: (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.stringArray()`: a `string_array`.
   *
   * ```text
   * %w( [‹text›] [bare_string [‹text› bare_string…]] [‹text›] )
   * ```
   */
  export interface StringArray {
    /** The children, in order. Each is `bare_string` */
    children?: Child<"bare_string">[];
  }
  /**
   * The input of `b.subshell()`: a `subshell`.
   *
   * ```text
   * ` [(interpolation | escape_sequence)…] `
   * ```
   */
  export interface Subshell {
    /** The children, in order. Each is one of `escape_sequence`, `interpolation`, `string_content` */
    children?: (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.superclass()`: a `superclass`.
   *
   * ```text
   * <
   * ```
   */
  export interface Superclass {
    /** The children, in order. Each is `_expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.symbolArray()`: a `symbol_array`.
   *
   * ```text
   * %i( [‹text›] [bare_symbol [‹text› bare_symbol…]] [‹text›] )
   * ```
   */
  export interface SymbolArray {
    /** The children, in order. Each is `bare_symbol` */
    children?: Child<"bare_symbol">[];
  }
  /**
   * The input of `b.testPattern()`: a `test_pattern`.
   *
   * ```text
   * ‹value› in ‹pattern›
   * ```
   */
  export interface TestPattern {
    /** `_pattern_top_expr_body` */
    pattern: Child<Kind.PatternTopExprBody> | Leaf | string;
    /** `_arg` */
    value: Child<Kind.Arg> | Leaf | string;
  }
  /**
   * The input of `b.then()`: a `then`.
   *
   * ```text
   * (; (; | empty_statement)… | [;] then [(; | empty_statement)…])
   * ```
   */
  export interface Then {
    /** The children, in order. Each is one of `_statement`, `empty_statement` */
    children?: (Child<Kind.Statement | "empty_statement"> | Leaf | string)[];
    /** Prints the `then` keyword. */
    then?: boolean;
  }
  /**
   * The input of `b.unary()`: a `unary`.
   *
   * ```text
   * ‹operator› ‹operand›
   * ```
   */
  export interface Unary {
    /** One of `_expression`, `_simple_numeric`, `parenthesized_statements`, `_statement`, `empty_statement`. Leave it out for an empty `parenthesized_statements`. */
    operand?:
      | Child<
          | Kind.Expression
          | Kind.SimpleNumeric
          | "parenthesized_statements"
          | Kind.Statement
          | "empty_statement"
        >
      | Leaf
      | string;
    /** `!`, `+`, `-`, `defined?`, `not`, `~` */
    operator: "!" | "+" | "-" | "defined?" | "not" | "~";
  }
  /**
   * The input of `b.undef()`: a `undef`.
   *
   * ```text
   * undef [,…]
   * ```
   */
  export interface Undef {
    /** The children, in order. Each is `_method_name` */
    children: (Child<Kind.MethodName> | Leaf | string)[];
  }
  /**
   * The input of `b.unless()`: a `unless`.
   *
   * ```text
   * unless ‹condition› (; | ‹consequence›) [‹alternative›] end
   * ```
   */
  export interface Unless {
    /** One of `else`, `elsif` */
    alternative?: Child<"else" | "elsif">;
    /** `_statement` */
    condition: Child<Kind.Statement> | Leaf | string;
    /** `then` */
    consequence?: Child<"then">;
  }
  /**
   * The input of `b.unlessGuard()`: a `unless_guard`.
   *
   * ```text
   * unless ‹condition›
   * ```
   */
  export interface UnlessGuard {
    /** `_expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.unlessModifier()`: a `unless_modifier`.
   *
   * ```text
   * ‹body› unless ‹condition›
   * ```
   */
  export interface UnlessModifier {
    /** `_statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `_expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.until()`: a `until`.
   *
   * ```text
   * until ‹condition› ‹body›
   * ```
   */
  export interface Until {
    /** `do` */
    body: Child<"do">;
    /** `_statement` */
    condition: Child<Kind.Statement> | Leaf | string;
  }
  /**
   * The input of `b.untilModifier()`: a `until_modifier`.
   *
   * ```text
   * ‹body› until ‹condition›
   * ```
   */
  export interface UntilModifier {
    /** `_statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `_expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.variableReferencePattern()`: a `variable_reference_pattern`.
   *
   * ```text
   * ^ ‹name›
   * ```
   */
  export interface VariableReferencePattern {
    /** One of `_nonlocal_variable`, `identifier` */
    name: Child<Kind.NonlocalVariable | "identifier"> | Leaf | string;
  }
  /**
   * The input of `b.when()`: a `when`.
   *
   * ```text
   * when ‹pattern› [, ‹pattern›…] (; | ‹body›)
   * ```
   */
  export interface When {
    /** `then` */
    body?: Child<"then">;
    /** `pattern` */
    pattern: Many<Child<"pattern">>;
  }
  /**
   * The input of `b.while()`: a `while`.
   *
   * ```text
   * while ‹condition› ‹body›
   * ```
   */
  export interface While {
    /** `do` */
    body: Child<"do">;
    /** `_statement` */
    condition: Child<Kind.Statement> | Leaf | string;
  }
  /**
   * The input of `b.whileModifier()`: a `while_modifier`.
   *
   * ```text
   * ‹body› while ‹condition›
   * ```
   */
  export interface WhileModifier {
    /** `_statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `_expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.yield()`: a `yield`.
   *
   * ```text
   * yield [argument_list]
   * ```
   */
  export interface Yield {
    /** The children, in order. Each is `argument_list` */
    children?: Child<"argument_list">[];
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `alias`.
   *
   * ```text
   * alias ‹name› ‹alias›
   * ```
   *
   * Required: `alias`, `name`.
   */
  alias(input: Input.Alias): Built<"alias">;
  /**
   * Builds a `alternative_pattern`.
   *
   * ```text
   * ‹alternatives› | ‹alternatives›…
   * ```
   *
   * Required: `alternatives`.
   */
  alternativePattern(input: Input.AlternativePattern): Built<"alternative_pattern">;
  /**
   * Builds a `argument_list`.
   *
   * ```text
   * ( [(splat_argument | hash_splat_argument | forward_argument | block_argument | pair) [, (splat_argument | hash_splat_argument | forward_arg…
   * ```
   *
   * Optional: `children`.
   */
  argumentList(
    input?:
      | Input.ArgumentList
      | (
          | Child<
              | Kind.Expression
              | "block_argument"
              | "forward_argument"
              | "hash_splat_argument"
              | "pair"
              | "splat_argument"
            >
          | Leaf
          | string
        )[],
  ): Built<"argument_list">;
  /**
   * Builds a `array`.
   *
   * ```text
   * [ [(splat_argument | hash_splat_argument | forward_argument | block_argument | pair) [, (splat_argument | hash_splat_argument | forward_arg…
   * ```
   *
   * Optional: `children`.
   */
  array(
    input?:
      | Input.Array
      | (
          | Child<
              | Kind.Expression
              | "block_argument"
              | "forward_argument"
              | "hash_splat_argument"
              | "pair"
              | "splat_argument"
            >
          | Leaf
          | string
        )[],
  ): Built<"array">;
  /**
   * Builds a `array_pattern`.
   *
   * ```text
   * ([ [splat_parameter | , (splat_parameter | , (splat_parameter | , | splat_parameter [,…]) | splat_parameter [,…]) | splat_parameter [,…]] ]…
   * ```
   *
   * Optional: `class`, `children`.
   */
  arrayPattern(
    input?: Input.ArrayPattern | (Child<Kind.PatternExpr | "splat_parameter"> | Leaf | string)[],
  ): Built<"array_pattern">;
  /**
   * Builds a `as_pattern`.
   *
   * ```text
   * ‹value› => ‹name›
   * ```
   *
   * Required: `name`, `value`.
   */
  asPattern(input: Input.AsPattern): Built<"as_pattern">;
  /**
   * Builds a `assignment`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   *
   * Required: `left`, `right`.
   */
  assignment(input: Input.Assignment): Built<"assignment">;
  /**
   * Builds a `bare_string`.
   *
   * ```text
   * (interpolation | escape_sequence)…
   * ```
   *
   * Required: `children`.
   */
  bareString(
    input:
      | Input.BareString
      | (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[],
  ): Built<"bare_string">;
  /**
   * Builds a `bare_symbol`.
   *
   * ```text
   * (interpolation | escape_sequence)…
   * ```
   *
   * Required: `children`.
   */
  bareSymbol(
    input:
      | Input.BareSymbol
      | (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[],
  ): Built<"bare_symbol">;
  /**
   * Builds a `begin`.
   *
   * ```text
   * begin [;] [(; | empty_statement)… [(rescue | else | ensure)…] | [(; | empty_statement)…] (rescue | else | ensure)…] end
   * ```
   *
   * Optional: `children`.
   */
  begin(
    input?:
      | Input.Begin
      | (
          | Child<Kind.Statement | "else" | "empty_statement" | "ensure" | "rescue">
          | Leaf
          | string
        )[],
  ): Built<"begin">;
  /**
   * Builds a `begin_block`.
   *
   * ```text
   * BEGIN { [(; | empty_statement)…] }
   * ```
   *
   * Optional: `children`.
   */
  beginBlock(
    input?: Input.BeginBlock | (Child<Kind.Statement | "empty_statement"> | Leaf | string)[],
  ): Built<"begin_block">;
  /**
   * Builds a `binary`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  binary(input: Input.Binary): Built<"binary">;
  /**
   * Builds a `block`.
   *
   * ```text
   * { [‹parameters›] [‹body›] }
   * ```
   *
   * Optional: `body`, `parameters`.
   */
  block(input?: Input.Block): Built<"block">;
  /**
   * Builds a `block_argument`.
   *
   * ```text
   * &
   * ```
   *
   * Optional: `children`.
   */
  blockArgument(
    input?: Input.BlockArgument | (Child<Kind.Arg> | Leaf | string)[],
  ): Built<"block_argument">;
  /**
   * Builds a `block_body`.
   *
   * ```text
   * (; | empty_statement)…
   * ```
   *
   * Required: `children`.
   */
  blockBody(
    input: Input.BlockBody | (Child<Kind.Statement | "empty_statement"> | Leaf | string)[],
  ): Built<"block_body">;
  /**
   * Builds a `block_parameter`.
   *
   * ```text
   * & [‹name›]
   * ```
   *
   * Optional: `name`.
   */
  blockParameter(input?: Input.BlockParameter): Built<"block_parameter">;
  /**
   * Builds a `block_parameters`.
   *
   * ```text
   * | [((identifier | splat_parameter | hash_splat_parameter | hash_splat_nil | forward_parameter | block_parameter | keyword_parameter | optio…
   * ```
   *
   * Optional: `locals`, `children`.
   */
  blockParameters(
    input?:
      | Input.BlockParameters
      | (
          | Child<
              | "block_parameter"
              | "destructured_parameter"
              | "forward_parameter"
              | "hash_splat_nil"
              | "hash_splat_parameter"
              | "identifier"
              | "keyword_parameter"
              | "optional_parameter"
              | "splat_parameter"
            >
          | Leaf
          | string
        )[],
  ): Built<"block_parameters">;
  /**
   * Builds a `body_statement`.
   *
   * ```text
   * ((; | empty_statement)… [(rescue | else | ensure)…] | [(; | empty_statement)…] (rescue | else | ensure)…)
   * ```
   *
   * Required: `children`.
   */
  bodyStatement(
    input:
      | Input.BodyStatement
      | (
          | Child<Kind.Statement | "else" | "empty_statement" | "ensure" | "rescue">
          | Leaf
          | string
        )[],
  ): Built<"body_statement">;
  /**
   * Builds a `break`.
   *
   * ```text
   * break [argument_list]
   * ```
   *
   * Optional: `children`.
   */
  break(input?: Input.Break | Child<"argument_list">[]): Built<"break">;
  /**
   * Builds a `call`.
   *
   * ```text
   * (((‹receiver› ‹operator› ‹method› | ‹method›) | ‹receiver› ‹operator›) ‹arguments› | ((‹receiver› ‹operator› ‹method› | ‹method›) | ‹receiv…
   * ```
   *
   * Optional: `arguments`, `block`, `method`, `operator`, `receiver`.
   */
  call(input?: Input.Call): Built<"call">;
  /**
   * Builds a `case`.
   *
   * ```text
   * case [‹value›] [;] [when…] [else] end
   * ```
   *
   * Optional: `value`, `children`.
   */
  case(input?: Input.Case | Child<"else" | "when">[]): Built<"case">;
  /**
   * Builds a `case_match`.
   *
   * ```text
   * case ‹value› [;] ‹clauses›… [‹else›] end
   * ```
   *
   * Required: `clauses`, `value`.
   * Optional: `else`.
   */
  caseMatch(input: Input.CaseMatch): Built<"case_match">;
  /**
   * Builds a `chained_string`.
   *
   * ```text
   * string string…
   * ```
   *
   * Required: `children`.
   */
  chainedString(input: Input.ChainedString | Child<"string">[]): Built<"chained_string">;
  /**
   * Builds a `class`.
   *
   * ```text
   * class ‹name› (‹superclass› ; | [;]) [‹body›] end
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `superclass`.
   */
  class(input: Input.Class): Built<"class">;
  /**
   * Builds a `complex`.
   *
   * ```text
   * ((integer | float) i | rational ri)
   * ```
   *
   * Required: `children`.
   * Keywords: `i`.
   */
  complex(
    input: Input.Complex | (Child<"float" | "integer" | "rational"> | Leaf | string)[],
  ): Built<"complex">;
  /**
   * Builds a `conditional`.
   *
   * ```text
   * ‹condition› ? ‹consequence› : ‹alternative›
   * ```
   *
   * Required: `alternative`, `condition`, `consequence`.
   */
  conditional(input: Input.Conditional): Built<"conditional">;
  /**
   * A `constant`, from its text.
   *
   * ```text
   * ‹text› ‹text›
   * ```
   */
  constant(text?: string): Built<"constant">;
  /**
   * Builds a `delimited_symbol`.
   *
   * ```text
   * :" [(interpolation | escape_sequence)…] "
   * ```
   *
   * Optional: `children`.
   */
  delimitedSymbol(
    input?:
      | Input.DelimitedSymbol
      | (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[],
  ): Built<"delimited_symbol">;
  /**
   * Builds a `destructured_left_assignment`.
   *
   * ```text
   * ( (rest_assignment | destructured_left_assignment) [, (rest_assignment | destructured_left_assignment)…] [,] )
   * ```
   *
   * Required: `children`.
   */
  destructuredLeftAssignment(
    input:
      | Input.DestructuredLeftAssignment
      | (Child<Kind.Lhs | "destructured_left_assignment" | "rest_assignment"> | Leaf | string)[],
  ): Built<"destructured_left_assignment">;
  /**
   * Builds a `destructured_parameter`.
   *
   * ```text
   * parameters
   * ```
   *
   * Optional: `children`.
   */
  destructuredParameter(
    input?:
      | Input.DestructuredParameter
      | (
          | Child<
              | "block_parameter"
              | "destructured_parameter"
              | "forward_parameter"
              | "hash_splat_nil"
              | "hash_splat_parameter"
              | "identifier"
              | "keyword_parameter"
              | "optional_parameter"
              | "splat_parameter"
            >
          | Leaf
          | string
        )[],
  ): Built<"destructured_parameter">;
  /**
   * Builds a `do`.
   *
   * ```text
   * (do | ;) [(; | empty_statement)…] end
   * ```
   *
   * Optional: `children`.
   * Keywords: `do`.
   */
  do(input?: Input.Do | (Child<Kind.Statement | "empty_statement"> | Leaf | string)[]): Built<"do">;
  /**
   * Builds a `do_block`.
   *
   * ```text
   * do [;] [‹parameters› [;]] [‹body›] end
   * ```
   *
   * Optional: `body`, `parameters`.
   */
  doBlock(input?: Input.DoBlock): Built<"do_block">;
  /**
   * Builds a `element_reference`.
   *
   * ```text
   * ‹object› [ [(splat_argument | hash_splat_argument | forward_argument | block_argument | pair) [, (splat_argument | hash_splat_argument | fo…
   * ```
   *
   * Required: `object`.
   * Optional: `block`, `children`.
   */
  elementReference(input: Input.ElementReference): Built<"element_reference">;
  /**
   * Builds a `else`.
   *
   * ```text
   * else [;] [(; | empty_statement)…]
   * ```
   *
   * Optional: `children`.
   */
  else(
    input?: Input.Else | (Child<Kind.Statement | "empty_statement"> | Leaf | string)[],
  ): Built<"else">;
  /**
   * Builds a `elsif`.
   *
   * ```text
   * elsif ‹condition› (; | ‹consequence›) [‹alternative›]
   * ```
   *
   * Required: `condition`.
   * Optional: `alternative`, `consequence`.
   */
  elsif(input: Input.Elsif): Built<"elsif">;
  /**
   * A `empty_statement`, from its text.
   *
   * ```text
   * ;
   * ```
   */
  emptyStatement(text?: string): Built<"empty_statement">;
  /**
   * Builds a `end_block`.
   *
   * ```text
   * END { [(; | empty_statement)…] }
   * ```
   *
   * Optional: `children`.
   */
  endBlock(
    input?: Input.EndBlock | (Child<Kind.Statement | "empty_statement"> | Leaf | string)[],
  ): Built<"end_block">;
  /**
   * Builds a `ensure`.
   *
   * ```text
   * ensure [(; | empty_statement)…]
   * ```
   *
   * Optional: `children`.
   */
  ensure(
    input?: Input.Ensure | (Child<Kind.Statement | "empty_statement"> | Leaf | string)[],
  ): Built<"ensure">;
  /**
   * Builds a `exception_variable`.
   *
   * ```text
   * =>
   * ```
   *
   * Required: `children`.
   */
  exceptionVariable(
    input: Input.ExceptionVariable | (Child<Kind.Lhs> | Leaf | string)[],
  ): Built<"exception_variable">;
  /**
   * Builds a `exceptions`.
   *
   * ```text
   * splat_argument [, splat_argument…]
   * ```
   *
   * Required: `children`.
   */
  exceptions(
    input: Input.Exceptions | (Child<Kind.Arg | "splat_argument"> | Leaf | string)[],
  ): Built<"exceptions">;
  /**
   * Builds a `expression_reference_pattern`.
   *
   * ```text
   * ^ ( ‹value› )
   * ```
   *
   * Required: `value`.
   */
  expressionReferencePattern(
    input: Input.ExpressionReferencePattern,
  ): Built<"expression_reference_pattern">;
  /**
   * Builds a `find_pattern`.
   *
   * ```text
   * ([ splat_parameter ,… , splat_parameter ] | ‹class› [ splat_parameter ,… , splat_parameter ] | ‹class› ( splat_parameter ,… , splat_paramet…
   * ```
   *
   * Required: `children`.
   * Optional: `class`.
   */
  findPattern(
    input: Input.FindPattern | (Child<Kind.PatternExpr | "splat_parameter"> | Leaf | string)[],
  ): Built<"find_pattern">;
  /**
   * Builds a `for`.
   *
   * ```text
   * for ‹pattern› ‹value› ‹body›
   * ```
   *
   * Required: `body`, `pattern`, `value`.
   */
  for(input: Input.For): Built<"for">;
  /**
   * A `forward_argument`, from its text.
   *
   * ```text
   * ...
   * ```
   */
  forwardArgument(text?: string): Built<"forward_argument">;
  /**
   * A `forward_parameter`, from its text.
   *
   * ```text
   * ...
   * ```
   */
  forwardParameter(text?: string): Built<"forward_parameter">;
  /**
   * Builds a `hash`.
   *
   * ```text
   * { [(pair | hash_splat_argument) [, (pair | hash_splat_argument)…] [,]] }
   * ```
   *
   * Optional: `children`.
   */
  hash(input?: Input.Hash | Child<"hash_splat_argument" | "pair">[]): Built<"hash">;
  /**
   * A `hash_key_symbol`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  hashKeySymbol(text?: string): Built<"hash_key_symbol">;
  /**
   * Builds a `hash_pattern`.
   *
   * ```text
   * ({ [keyword_pattern [, keyword_pattern…] [,] | keyword_pattern [, keyword_pattern…] , (hash_splat_parameter | hash_splat_nil) | (hash_splat…
   * ```
   *
   * Optional: `class`, `children`.
   */
  hashPattern(
    input?:
      | Input.HashPattern
      | (Child<"hash_splat_nil" | "hash_splat_parameter" | "keyword_pattern"> | Leaf | string)[],
  ): Built<"hash_pattern">;
  /**
   * Builds a `hash_splat_argument`.
   *
   * ```text
   * **
   * ```
   *
   * Optional: `children`.
   */
  hashSplatArgument(
    input?: Input.HashSplatArgument | (Child<Kind.Arg> | Leaf | string)[],
  ): Built<"hash_splat_argument">;
  /**
   * A `hash_splat_nil`, from its text.
   *
   * ```text
   * ** nil
   * ```
   */
  hashSplatNil(text?: string): Built<"hash_splat_nil">;
  /**
   * Builds a `hash_splat_parameter`.
   *
   * ```text
   * ** [‹name›]
   * ```
   *
   * Optional: `name`.
   */
  hashSplatParameter(input?: Input.HashSplatParameter): Built<"hash_splat_parameter">;
  /**
   * Builds a `heredoc_body`.
   *
   * ```text
   * [(interpolation | escape_sequence)…]
   * ```
   *
   * Required: `children`.
   */
  heredocBody(
    input:
      | Input.HeredocBody
      | (
          | Child<"escape_sequence" | "heredoc_content" | "heredoc_end" | "interpolation">
          | Leaf
          | string
        )[],
  ): Built<"heredoc_body">;
  /**
   * A `identifier`, from its text.
   *
   * ```text
   * ‹text› ‹text›
   * ```
   */
  identifier(text?: string): Built<"identifier">;
  /**
   * Builds a `if`.
   *
   * ```text
   * if ‹condition› (; | ‹consequence›) [‹alternative›] end
   * ```
   *
   * Required: `condition`.
   * Optional: `alternative`, `consequence`.
   */
  if(input: Input.If): Built<"if">;
  /**
   * Builds a `if_guard`.
   *
   * ```text
   * if ‹condition›
   * ```
   *
   * Required: `condition`.
   */
  ifGuard(input: Input.IfGuard): Built<"if_guard">;
  /**
   * Builds a `if_modifier`.
   *
   * ```text
   * ‹body› if ‹condition›
   * ```
   *
   * Required: `body`, `condition`.
   */
  ifModifier(input: Input.IfModifier): Built<"if_modifier">;
  /**
   * Builds a `in`.
   *
   * Required: `children`.
   */
  in(input: Input.In | (Child<Kind.Arg> | Leaf | string)[]): Built<"in">;
  /**
   * Builds a `in_clause`.
   *
   * ```text
   * in ‹pattern› [‹guard›] (; | ‹body›)
   * ```
   *
   * Required: `pattern`.
   * Optional: `body`, `guard`.
   */
  inClause(input: Input.InClause): Built<"in_clause">;
  /**
   * Builds a `interpolation`.
   *
   * ```text
   * #{ [(; | empty_statement)…] }
   * ```
   *
   * Optional: `children`.
   */
  interpolation(
    input?:
      | Input.Interpolation
      | (Child<Kind.NonlocalVariable | Kind.Statement | "empty_statement"> | Leaf | string)[],
  ): Built<"interpolation">;
  /**
   * Builds a `keyword_parameter`.
   *
   * ```text
   * ‹name› : [‹value›]
   * ```
   *
   * Required: `name`.
   * Optional: `value`.
   */
  keywordParameter(input: Input.KeywordParameter): Built<"keyword_parameter">;
  /**
   * Builds a `keyword_pattern`.
   *
   * ```text
   * ‹key› : [‹value›]
   * ```
   *
   * Required: `key`.
   * Optional: `value`.
   */
  keywordPattern(input: Input.KeywordPattern): Built<"keyword_pattern">;
  /**
   * Builds a `lambda`.
   *
   * ```text
   * -> [‹parameters›] ‹body›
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
   * parameters
   * ```
   *
   * Optional: `children`.
   */
  lambdaParameters(
    input?:
      | Input.LambdaParameters
      | (
          | Child<
              | "block_parameter"
              | "destructured_parameter"
              | "forward_parameter"
              | "hash_splat_nil"
              | "hash_splat_parameter"
              | "identifier"
              | "keyword_parameter"
              | "optional_parameter"
              | "splat_parameter"
            >
          | Leaf
          | string
        )[],
  ): Built<"lambda_parameters">;
  /**
   * Builds a `left_assignment_list`.
   *
   * ```text
   * (rest_assignment | destructured_left_assignment) [, (rest_assignment | destructured_left_assignment)…] [,]
   * ```
   *
   * Required: `children`.
   */
  leftAssignmentList(
    input:
      | Input.LeftAssignmentList
      | (Child<Kind.Lhs | "destructured_left_assignment" | "rest_assignment"> | Leaf | string)[],
  ): Built<"left_assignment_list">;
  /**
   * Builds a `match_pattern`.
   *
   * ```text
   * ‹value› => ‹pattern›
   * ```
   *
   * Required: `pattern`, `value`.
   */
  matchPattern(input: Input.MatchPattern): Built<"match_pattern">;
  /**
   * Builds a `method`.
   *
   * ```text
   * def ‹name› (= ‹body› | ‹parameters› ([;] [‹body›] end | = ‹body›) | [‹parameters›] ; [‹body›] end)
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`.
   * Keywords: `end`.
   */
  method(input: Input.Method): Built<"method">;
  /**
   * Builds a `method_parameters`.
   *
   * ```text
   * parameters
   * ```
   *
   * Optional: `children`.
   */
  methodParameters(
    input?:
      | Input.MethodParameters
      | (
          | Child<
              | "block_parameter"
              | "destructured_parameter"
              | "forward_parameter"
              | "hash_splat_nil"
              | "hash_splat_parameter"
              | "identifier"
              | "keyword_parameter"
              | "optional_parameter"
              | "splat_parameter"
            >
          | Leaf
          | string
        )[],
  ): Built<"method_parameters">;
  /**
   * Builds a `module`.
   *
   * ```text
   * module ‹name› [;] [‹body›] end
   * ```
   *
   * Required: `name`.
   * Optional: `body`.
   */
  module(input: Input.Module): Built<"module">;
  /**
   * Builds a `next`.
   *
   * ```text
   * next [argument_list]
   * ```
   *
   * Optional: `children`.
   */
  next(input?: Input.Next | Child<"argument_list">[]): Built<"next">;
  /** A `nil`, from its text. */
  nil(text?: string): Built<"nil">;
  /**
   * A `operator`, from its text.
   *
   * ```text
   * (.. | | | ^ | & | <=> | == | === | =~ | > | >= | < | <= | + | != | - | * | / | % | ! | !~ | ** | << | >> | ~ | +@ | -@ | ~@ | [] | []= | `)
   * ```
   */
  operator(text?: string): Built<"operator">;
  /**
   * Builds a `operator_assignment`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  operatorAssignment(input: Input.OperatorAssignment): Built<"operator_assignment">;
  /**
   * Builds a `optional_parameter`.
   *
   * ```text
   * ‹name› = ‹value›
   * ```
   *
   * Required: `name`, `value`.
   */
  optionalParameter(input: Input.OptionalParameter): Built<"optional_parameter">;
  /**
   * Builds a `pair`.
   *
   * ```text
   * (‹key› => ‹value› | ‹key› : ‹value› | ‹key› : [‹value›])
   * ```
   *
   * Required: `key`.
   * Optional: `value`.
   */
  pair(input: Input.Pair): Built<"pair">;
  /**
   * Builds a `parenthesized_pattern`.
   *
   * ```text
   * ( )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedPattern(
    input: Input.ParenthesizedPattern | (Child<Kind.PatternExpr> | Leaf | string)[],
  ): Built<"parenthesized_pattern">;
  /**
   * Builds a `parenthesized_statements`.
   *
   * ```text
   * ( [(; | empty_statement)…] )
   * ```
   *
   * Optional: `children`.
   */
  parenthesizedStatements(
    input?:
      | Input.ParenthesizedStatements
      | (Child<Kind.Statement | "empty_statement"> | Leaf | string)[],
  ): Built<"parenthesized_statements">;
  /**
   * Builds a `pattern`.
   *
   * ```text
   * splat_argument
   * ```
   *
   * Required: `children`.
   */
  pattern(
    input: Input.Pattern | (Child<Kind.Arg | "splat_argument"> | Leaf | string)[],
  ): Built<"pattern">;
  /**
   * Builds a `program`.
   *
   * ```text
   * [(; | empty_statement)…] [‹text› uninterpreted]
   * ```
   *
   * Optional: `children`.
   */
  program(
    input?:
      | Input.Program
      | (Child<Kind.Statement | "empty_statement" | "uninterpreted"> | Leaf | string)[],
  ): Built<"program">;
  /**
   * Builds a `range`.
   *
   * ```text
   * (‹begin› ‹operator› ‹end› | ‹operator› ‹end› | ‹begin› ‹operator›)
   * ```
   *
   * Required: `operator`.
   * Optional: `begin`, `end`.
   */
  range(input: Input.Range): Built<"range">;
  /**
   * Builds a `rational`.
   *
   * ```text
   * (integer | float) r
   * ```
   *
   * Required: `children`.
   */
  rational(
    input: Input.Rational | (Child<"float" | "integer"> | Leaf | string)[],
  ): Built<"rational">;
  /**
   * Builds a `redo`.
   *
   * ```text
   * redo [argument_list]
   * ```
   *
   * Optional: `children`.
   */
  redo(input?: Input.Redo | Child<"argument_list">[]): Built<"redo">;
  /**
   * Builds a `regex`.
   *
   * ```text
   * / [(interpolation | escape_sequence)…] /
   * ```
   *
   * Optional: `children`.
   */
  regex(
    input?:
      | Input.Regex
      | (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[],
  ): Built<"regex">;
  /**
   * Builds a `rescue`.
   *
   * ```text
   * rescue [‹exceptions›] [‹variable›] (; | ‹body›)
   * ```
   *
   * Optional: `body`, `exceptions`, `variable`.
   */
  rescue(input?: Input.Rescue): Built<"rescue">;
  /**
   * Builds a `rescue_modifier`.
   *
   * ```text
   * ‹body› rescue ‹handler›
   * ```
   *
   * Required: `body`, `handler`.
   */
  rescueModifier(input: Input.RescueModifier): Built<"rescue_modifier">;
  /**
   * Builds a `rest_assignment`.
   *
   * ```text
   * *
   * ```
   *
   * Optional: `children`.
   */
  restAssignment(
    input?: Input.RestAssignment | (Child<Kind.Lhs> | Leaf | string)[],
  ): Built<"rest_assignment">;
  /**
   * Builds a `retry`.
   *
   * ```text
   * retry [argument_list]
   * ```
   *
   * Optional: `children`.
   */
  retry(input?: Input.Retry | Child<"argument_list">[]): Built<"retry">;
  /**
   * Builds a `return`.
   *
   * ```text
   * return [argument_list]
   * ```
   *
   * Optional: `children`.
   */
  return(input?: Input.Return | Child<"argument_list">[]): Built<"return">;
  /**
   * Builds a `right_assignment_list`.
   *
   * ```text
   * splat_argument [, splat_argument…]
   * ```
   *
   * Required: `children`.
   */
  rightAssignmentList(
    input: Input.RightAssignmentList | (Child<Kind.Arg | "splat_argument"> | Leaf | string)[],
  ): Built<"right_assignment_list">;
  /**
   * Builds a `scope_resolution`.
   *
   * ```text
   * (:: | ‹scope› ::) ‹name›
   * ```
   *
   * Required: `name`.
   * Optional: `scope`.
   */
  scopeResolution(input: Input.ScopeResolution): Built<"scope_resolution">;
  /**
   * Builds a `setter`.
   *
   * ```text
   * ‹name› =
   * ```
   *
   * Required: `name`.
   */
  setter(input: Input.Setter): Built<"setter">;
  /**
   * Builds a `singleton_class`.
   *
   * ```text
   * class << ‹value› ; [‹body›] end
   * ```
   *
   * Required: `value`.
   * Optional: `body`.
   */
  singletonClass(input: Input.SingletonClass): Built<"singleton_class">;
  /**
   * Builds a `singleton_method`.
   *
   * ```text
   * def (‹object› | ( ‹object› )) (. | ::) ‹name› (= ‹body› | ‹parameters› ([;] [‹body›] end | = ‹body›) | [‹parameters›] ; [‹body›] end)
   * ```
   *
   * Required: `name`, `object`.
   * Optional: `body`, `parameters`.
   * Keywords: `end`.
   */
  singletonMethod(input: Input.SingletonMethod): Built<"singleton_method">;
  /**
   * Builds a `splat_argument`.
   *
   * ```text
   * *
   * ```
   *
   * Optional: `children`.
   */
  splatArgument(
    input?: Input.SplatArgument | (Child<Kind.Arg> | Leaf | string)[],
  ): Built<"splat_argument">;
  /**
   * Builds a `splat_parameter`.
   *
   * ```text
   * * [‹name›]
   * ```
   *
   * Optional: `name`.
   */
  splatParameter(input?: Input.SplatParameter): Built<"splat_parameter">;
  /**
   * Builds a `string`.
   *
   * ```text
   * " [(interpolation | escape_sequence)…] "
   * ```
   *
   * Optional: `children`.
   */
  string(
    input?:
      | Input.String
      | (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[],
  ): Built<"string">;
  /**
   * Builds a `string_array`.
   *
   * ```text
   * %w( [‹text›] [bare_string [‹text› bare_string…]] [‹text›] )
   * ```
   *
   * Optional: `children`.
   */
  stringArray(input?: Input.StringArray | Child<"bare_string">[]): Built<"string_array">;
  /**
   * Builds a `subshell`.
   *
   * ```text
   * ` [(interpolation | escape_sequence)…] `
   * ```
   *
   * Optional: `children`.
   */
  subshell(
    input?:
      | Input.Subshell
      | (Child<"escape_sequence" | "interpolation" | "string_content"> | Leaf | string)[],
  ): Built<"subshell">;
  /**
   * Builds a `superclass`.
   *
   * ```text
   * <
   * ```
   *
   * Required: `children`.
   */
  superclass(
    input: Input.Superclass | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"superclass">;
  /**
   * Builds a `symbol_array`.
   *
   * ```text
   * %i( [‹text›] [bare_symbol [‹text› bare_symbol…]] [‹text›] )
   * ```
   *
   * Optional: `children`.
   */
  symbolArray(input?: Input.SymbolArray | Child<"bare_symbol">[]): Built<"symbol_array">;
  /**
   * Builds a `test_pattern`.
   *
   * ```text
   * ‹value› in ‹pattern›
   * ```
   *
   * Required: `pattern`, `value`.
   */
  testPattern(input: Input.TestPattern): Built<"test_pattern">;
  /**
   * Builds a `then`.
   *
   * ```text
   * (; (; | empty_statement)… | [;] then [(; | empty_statement)…])
   * ```
   *
   * Optional: `children`.
   * Keywords: `then`.
   */
  then(
    input?: Input.Then | (Child<Kind.Statement | "empty_statement"> | Leaf | string)[],
  ): Built<"then">;
  /**
   * Builds a `unary`.
   *
   * ```text
   * ‹operator› ‹operand›
   * ```
   *
   * Required: `operator`.
   * Optional: `operand`.
   */
  unary(input: Input.Unary): Built<"unary">;
  /**
   * Builds a `undef`.
   *
   * ```text
   * undef [,…]
   * ```
   *
   * Required: `children`.
   */
  undef(input: Input.Undef | (Child<Kind.MethodName> | Leaf | string)[]): Built<"undef">;
  /**
   * Builds a `unless`.
   *
   * ```text
   * unless ‹condition› (; | ‹consequence›) [‹alternative›] end
   * ```
   *
   * Required: `condition`.
   * Optional: `alternative`, `consequence`.
   */
  unless(input: Input.Unless): Built<"unless">;
  /**
   * Builds a `unless_guard`.
   *
   * ```text
   * unless ‹condition›
   * ```
   *
   * Required: `condition`.
   */
  unlessGuard(input: Input.UnlessGuard): Built<"unless_guard">;
  /**
   * Builds a `unless_modifier`.
   *
   * ```text
   * ‹body› unless ‹condition›
   * ```
   *
   * Required: `body`, `condition`.
   */
  unlessModifier(input: Input.UnlessModifier): Built<"unless_modifier">;
  /**
   * Builds a `until`.
   *
   * ```text
   * until ‹condition› ‹body›
   * ```
   *
   * Required: `body`, `condition`.
   */
  until(input: Input.Until): Built<"until">;
  /**
   * Builds a `until_modifier`.
   *
   * ```text
   * ‹body› until ‹condition›
   * ```
   *
   * Required: `body`, `condition`.
   */
  untilModifier(input: Input.UntilModifier): Built<"until_modifier">;
  /**
   * Builds a `variable_reference_pattern`.
   *
   * ```text
   * ^ ‹name›
   * ```
   *
   * Required: `name`.
   */
  variableReferencePattern(
    input: Input.VariableReferencePattern,
  ): Built<"variable_reference_pattern">;
  /**
   * Builds a `when`.
   *
   * ```text
   * when ‹pattern› [, ‹pattern›…] (; | ‹body›)
   * ```
   *
   * Required: `pattern`.
   * Optional: `body`.
   */
  when(input: Input.When): Built<"when">;
  /**
   * Builds a `while`.
   *
   * ```text
   * while ‹condition› ‹body›
   * ```
   *
   * Required: `body`, `condition`.
   */
  while(input: Input.While): Built<"while">;
  /**
   * Builds a `while_modifier`.
   *
   * ```text
   * ‹body› while ‹condition›
   * ```
   *
   * Required: `body`, `condition`.
   */
  whileModifier(input: Input.WhileModifier): Built<"while_modifier">;
  /**
   * Builds a `yield`.
   *
   * ```text
   * yield [argument_list]
   * ```
   *
   * Optional: `children`.
   */
  yield(input?: Input.Yield | Child<"argument_list">[]): Built<"yield">;
  /**
   * A `character`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  character(text?: string): Built<"character">;
  /**
   * A `class_variable`, from its text.
   *
   * ```text
   * @@ ‹text› ‹text›
   * ```
   */
  classVariable(text?: string): Built<"class_variable">;
  /**
   * A `comment`, from its text.
   *
   * ```text
   * (# ‹text› | ‹text› [‹text›…] ‹text›)
   * ```
   */
  comment(text?: string): Built<"comment">;
  /**
   * A `encoding`, from its text.
   *
   * ```text
   * __ENCODING__
   * ```
   */
  encoding(text?: string): Built<"encoding">;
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
   * A `file`, from its text.
   *
   * ```text
   * __FILE__
   * ```
   */
  file(text?: string): Built<"file">;
  /**
   * A `float`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  float(text?: string): Built<"float">;
  /**
   * A `global_variable`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  globalVariable(text?: string): Built<"global_variable">;
  /** A `heredoc_beginning`, from its text. */
  heredocBeginning(text?: string): Built<"heredoc_beginning">;
  /** A `heredoc_content`, from its text. */
  heredocContent(text?: string): Built<"heredoc_content">;
  /** A `heredoc_end`, from its text. */
  heredocEnd(text?: string): Built<"heredoc_end">;
  /**
   * A `instance_variable`, from its text.
   *
   * ```text
   * @ ‹text› ‹text›
   * ```
   */
  instanceVariable(text?: string): Built<"instance_variable">;
  /**
   * A `integer`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  integer(text?: string): Built<"integer">;
  /**
   * A `line`, from its text.
   *
   * ```text
   * __LINE__
   * ```
   */
  line(text?: string): Built<"line">;
  /** A `self`, from its text. */
  self(text?: string): Built<"self">;
  /** A `simple_symbol`, from its text. */
  simpleSymbol(text?: string): Built<"simple_symbol">;
  /** A `string_content`, from its text. */
  stringContent(text?: string): Built<"string_content">;
  /** A `super`, from its text. */
  super(text?: string): Built<"super">;
  /** A `true`, from its text. */
  true(text?: string): Built<"true">;
  /**
   * A `uninterpreted`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  uninterpreted(text?: string): Built<"uninterpreted">;
}
