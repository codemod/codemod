// Auto-generated from tree-sitter-javascript
/* eslint-disable */
/* prettier-ignore */
type javascriptTypes = {"declaration":{"type":"declaration","named":true,"subtypes":[{"type":"class_declaration","named":true},{"type":"function_declaration","named":true},{"type":"generator_function_declaration","named":true},{"type":"lexical_declaration","named":true},{"type":"variable_declaration","named":true}]},"expression":{"type":"expression","named":true,"subtypes":[{"type":"assignment_expression","named":true},{"type":"augmented_assignment_expression","named":true},{"type":"await_expression","named":true},{"type":"binary_expression","named":true},{"type":"glimmer_template","named":true},{"type":"jsx_element","named":true},{"type":"jsx_self_closing_element","named":true},{"type":"new_expression","named":true},{"type":"primary_expression","named":true},{"type":"ternary_expression","named":true},{"type":"unary_expression","named":true},{"type":"update_expression","named":true},{"type":"yield_expression","named":true}]},"pattern":{"type":"pattern","named":true,"subtypes":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"object_pattern","named":true},{"type":"rest_pattern","named":true},{"type":"subscript_expression","named":true},{"type":"undefined","named":true}]},"primary_expression":{"type":"primary_expression","named":true,"subtypes":[{"type":"array","named":true},{"type":"arrow_function","named":true},{"type":"call_expression","named":true},{"type":"class","named":true},{"type":"false","named":true},{"type":"function_expression","named":true},{"type":"generator_function","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"meta_property","named":true},{"type":"null","named":true},{"type":"number","named":true},{"type":"object","named":true},{"type":"parenthesized_expression","named":true},{"type":"regex","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"super","named":true},{"type":"template_string","named":true},{"type":"this","named":true},{"type":"true","named":true},{"type":"undefined","named":true}]},"statement":{"type":"statement","named":true,"subtypes":[{"type":"break_statement","named":true},{"type":"continue_statement","named":true},{"type":"debugger_statement","named":true},{"type":"declaration","named":true},{"type":"do_statement","named":true},{"type":"empty_statement","named":true},{"type":"export_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_in_statement","named":true},{"type":"for_statement","named":true},{"type":"if_statement","named":true},{"type":"import_statement","named":true},{"type":"labeled_statement","named":true},{"type":"return_statement","named":true},{"type":"statement_block","named":true},{"type":"switch_statement","named":true},{"type":"throw_statement","named":true},{"type":"try_statement","named":true},{"type":"while_statement","named":true},{"type":"with_statement","named":true}]},"arguments":{"type":"arguments","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"spread_element","named":true}]}},"array":{"type":"array","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"spread_element","named":true}]}},"array_pattern":{"type":"array_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"assignment_pattern","named":true},{"type":"pattern","named":true}]}},"arrow_function":{"type":"arrow_function","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"statement_block","named":true}]},"parameter":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":false,"types":[{"type":"formal_parameters","named":true}]}}},"assignment_expression":{"type":"assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"object_pattern","named":true},{"type":"parenthesized_expression","named":true},{"type":"subscript_expression","named":true},{"type":"undefined","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"assignment_pattern":{"type":"assignment_pattern","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"augmented_assignment_expression":{"type":"augmented_assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"subscript_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"await_expression":{"type":"await_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"binary_expression":{"type":"binary_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"private_property_identifier","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"break_statement":{"type":"break_statement","named":true,"fields":{"label":{"multiple":false,"required":false,"types":[{"type":"statement_identifier","named":true}]}}},"call_expression":{"type":"call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"arguments","named":true},{"type":"template_string","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"import","named":true}]},"optional_chain":{"multiple":false,"required":false,"types":[{"type":"optional_chain","named":true}]}}},"catch_clause":{"type":"catch_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"parameter":{"multiple":false,"required":false,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"object_pattern","named":true}]}}},"class":{"type":"class","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"class_body","named":true}]},"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"class_heritage","named":true}]}},"class_body":{"type":"class_body","named":true,"fields":{"member":{"multiple":true,"required":false,"types":[{"type":"class_static_block","named":true},{"type":"field_definition","named":true},{"type":"method_definition","named":true}]},"template":{"multiple":true,"required":false,"types":[{"type":"glimmer_template","named":true}]}}},"class_declaration":{"type":"class_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"class_body","named":true}]},"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"class_heritage","named":true}]}},"class_heritage":{"type":"class_heritage","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"class_static_block":{"type":"class_static_block","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]}}},"computed_property_name":{"type":"computed_property_name","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"continue_statement":{"type":"continue_statement","named":true,"fields":{"label":{"multiple":false,"required":false,"types":[{"type":"statement_identifier","named":true}]}}},"debugger_statement":{"type":"debugger_statement","named":true,"fields":{}},"decorator":{"type":"decorator","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"call_expression","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true}]}},"do_statement":{"type":"do_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"else_clause":{"type":"else_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}},"empty_statement":{"type":"empty_statement","named":true,"fields":{}},"export_clause":{"type":"export_clause","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"export_specifier","named":true}]}},"export_specifier":{"type":"export_specifier","named":true,"fields":{"alias":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"string","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"string","named":true}]}}},"export_statement":{"type":"export_statement","named":true,"fields":{"declaration":{"multiple":false,"required":false,"types":[{"type":"declaration","named":true}]},"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"source":{"multiple":false,"required":false,"types":[{"type":"string","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"export_clause","named":true},{"type":"namespace_export","named":true}]}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"field_definition":{"type":"field_definition","named":true,"fields":{"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"property":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"finally_clause":{"type":"finally_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]}}},"for_in_statement":{"type":"for_in_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"kind":{"multiple":false,"required":false,"types":[]},"left":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"object_pattern","named":true},{"type":"parenthesized_expression","named":true},{"type":"subscript_expression","named":true},{"type":"undefined","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"for_statement":{"type":"for_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":true,"required":true,"types":[{"type":"empty_statement","named":true},{"type":"expression","named":true},{"type":"sequence_expression","named":true}]},"increment":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]},"initializer":{"multiple":false,"required":true,"types":[{"type":"empty_statement","named":true},{"type":"expression","named":true},{"type":"lexical_declaration","named":true},{"type":"sequence_expression","named":true},{"type":"variable_declaration","named":true}]}}},"formal_parameters":{"type":"formal_parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"assignment_pattern","named":true},{"type":"pattern","named":true}]}},"function_declaration":{"type":"function_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]}}},"function_expression":{"type":"function_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]}}},"generator_function":{"type":"generator_function","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]}}},"generator_function_declaration":{"type":"generator_function_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]}}},"glimmer_template":{"type":"glimmer_template","named":true,"fields":{"close_tag":{"multiple":false,"required":true,"types":[{"type":"glimmer_closing_tag","named":true}]},"open_tag":{"multiple":false,"required":true,"types":[{"type":"glimmer_opening_tag","named":true}]}}},"if_statement":{"type":"if_statement","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else_clause","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}}},"import":{"type":"import","named":true,"fields":{}},"import_attribute":{"type":"import_attribute","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"object","named":true}]}},"import_clause":{"type":"import_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"named_imports","named":true},{"type":"namespace_import","named":true}]}},"import_specifier":{"type":"import_specifier","named":true,"fields":{"alias":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"string","named":true}]}}},"import_statement":{"type":"import_statement","named":true,"fields":{"source":{"multiple":false,"required":true,"types":[{"type":"string","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"import_attribute","named":true},{"type":"import_clause","named":true}]}},"jsx_attribute":{"type":"jsx_attribute","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"jsx_element","named":true},{"type":"jsx_expression","named":true},{"type":"jsx_namespace_name","named":true},{"type":"jsx_self_closing_element","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]}},"jsx_closing_element":{"type":"jsx_closing_element","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"jsx_namespace_name","named":true},{"type":"member_expression","named":true}]}}},"jsx_element":{"type":"jsx_element","named":true,"fields":{"close_tag":{"multiple":false,"required":true,"types":[{"type":"jsx_closing_element","named":true}]},"open_tag":{"multiple":false,"required":true,"types":[{"type":"jsx_opening_element","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"html_character_reference","named":true},{"type":"jsx_element","named":true},{"type":"jsx_expression","named":true},{"type":"jsx_self_closing_element","named":true},{"type":"jsx_text","named":true}]}},"jsx_expression":{"type":"jsx_expression","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true},{"type":"spread_element","named":true}]}},"jsx_namespace_name":{"type":"jsx_namespace_name","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]}},"jsx_opening_element":{"type":"jsx_opening_element","named":true,"fields":{"attribute":{"multiple":true,"required":false,"types":[{"type":"jsx_attribute","named":true},{"type":"jsx_expression","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"jsx_namespace_name","named":true},{"type":"member_expression","named":true}]}}},"jsx_self_closing_element":{"type":"jsx_self_closing_element","named":true,"fields":{"attribute":{"multiple":true,"required":false,"types":[{"type":"jsx_attribute","named":true},{"type":"jsx_expression","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"jsx_namespace_name","named":true},{"type":"member_expression","named":true}]}}},"labeled_statement":{"type":"labeled_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"label":{"multiple":false,"required":true,"types":[{"type":"statement_identifier","named":true}]}}},"lexical_declaration":{"type":"lexical_declaration","named":true,"fields":{"kind":{"multiple":false,"required":true,"types":[]}},"children":{"multiple":true,"required":true,"types":[{"type":"variable_declarator","named":true}]}},"member_expression":{"type":"member_expression","named":true,"fields":{"object":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"import","named":true}]},"optional_chain":{"multiple":false,"required":false,"types":[{"type":"optional_chain","named":true}]},"property":{"multiple":false,"required":true,"types":[{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true}]}}},"meta_property":{"type":"meta_property","named":true,"fields":{}},"method_definition":{"type":"method_definition","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]}}},"named_imports":{"type":"named_imports","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"import_specifier","named":true}]}},"namespace_export":{"type":"namespace_export","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"string","named":true}]}},"namespace_import":{"type":"namespace_import","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"new_expression":{"type":"new_expression","named":true,"fields":{"arguments":{"multiple":false,"required":false,"types":[{"type":"arguments","named":true}]},"constructor":{"multiple":false,"required":true,"types":[{"type":"new_expression","named":true},{"type":"primary_expression","named":true}]}}},"object":{"type":"object","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"method_definition","named":true},{"type":"pair","named":true},{"type":"shorthand_property_identifier","named":true},{"type":"spread_element","named":true}]}},"object_assignment_pattern":{"type":"object_assignment_pattern","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"object_pattern","named":true},{"type":"shorthand_property_identifier_pattern","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"object_pattern":{"type":"object_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"object_assignment_pattern","named":true},{"type":"pair_pattern","named":true},{"type":"rest_pattern","named":true},{"type":"shorthand_property_identifier_pattern","named":true}]}},"pair":{"type":"pair","named":true,"fields":{"key":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"pair_pattern":{"type":"pair_pattern","named":true,"fields":{"key":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"assignment_pattern","named":true},{"type":"pattern","named":true}]}}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"program":{"type":"program","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"hash_bang_line","named":true},{"type":"statement","named":true}]}},"regex":{"type":"regex","named":true,"fields":{"flags":{"multiple":false,"required":false,"types":[{"type":"regex_flags","named":true}]},"pattern":{"multiple":false,"required":true,"types":[{"type":"regex_pattern","named":true}]}}},"rest_pattern":{"type":"rest_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"object_pattern","named":true},{"type":"subscript_expression","named":true},{"type":"undefined","named":true}]}},"return_statement":{"type":"return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"sequence_expression":{"type":"sequence_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"spread_element":{"type":"spread_element","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"statement_block":{"type":"statement_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}},"string":{"type":"string","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"html_character_reference","named":true},{"type":"string_fragment","named":true}]}},"subscript_expression":{"type":"subscript_expression","named":true,"fields":{"index":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"optional_chain":{"multiple":false,"required":false,"types":[{"type":"optional_chain","named":true}]}}},"switch_body":{"type":"switch_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"switch_case","named":true},{"type":"switch_default","named":true}]}},"switch_case":{"type":"switch_case","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}}},"switch_default":{"type":"switch_default","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}}},"switch_statement":{"type":"switch_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"switch_body","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"template_string":{"type":"template_string","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"string_fragment","named":true},{"type":"template_substitution","named":true}]}},"template_substitution":{"type":"template_substitution","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"ternary_expression":{"type":"ternary_expression","named":true,"fields":{"alternative":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"throw_statement":{"type":"throw_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"try_statement":{"type":"try_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"finalizer":{"multiple":false,"required":false,"types":[{"type":"finally_clause","named":true}]},"handler":{"multiple":false,"required":false,"types":[{"type":"catch_clause","named":true}]}}},"unary_expression":{"type":"unary_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"update_expression":{"type":"update_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"variable_declaration":{"type":"variable_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"variable_declarator","named":true}]}},"variable_declarator":{"type":"variable_declarator","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"object_pattern","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"while_statement":{"type":"while_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"with_statement":{"type":"with_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"yield_expression":{"type":"yield_expression","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"comment":{"type":"comment","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"false":{"type":"false","named":true},"glimmer_closing_tag":{"type":"glimmer_closing_tag","named":true},"glimmer_opening_tag":{"type":"glimmer_opening_tag","named":true},"hash_bang_line":{"type":"hash_bang_line","named":true},"html_character_reference":{"type":"html_character_reference","named":true},"html_comment":{"type":"html_comment","named":true},"identifier":{"type":"identifier","named":true},"jsx_text":{"type":"jsx_text","named":true},"null":{"type":"null","named":true},"number":{"type":"number","named":true},"optional_chain":{"type":"optional_chain","named":true},"private_property_identifier":{"type":"private_property_identifier","named":true},"property_identifier":{"type":"property_identifier","named":true},"regex_flags":{"type":"regex_flags","named":true},"regex_pattern":{"type":"regex_pattern","named":true},"shorthand_property_identifier":{"type":"shorthand_property_identifier","named":true},"shorthand_property_identifier_pattern":{"type":"shorthand_property_identifier_pattern","named":true},"statement_identifier":{"type":"statement_identifier","named":true},"string_fragment":{"type":"string_fragment","named":true},"super":{"type":"super","named":true},"this":{"type":"this","named":true},"true":{"type":"true","named":true},"undefined":{"type":"undefined","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = javascriptTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "debugger_statement"
  | "empty_statement"
  | "import"
  | "meta_property"
  | "comment"
  | "escape_sequence"
  | "false"
  | "hash_bang_line"
  | "html_character_reference"
  | "html_comment"
  | "identifier"
  | "jsx_text"
  | "null"
  | "number"
  | "optional_chain"
  | "private_property_identifier"
  | "property_identifier"
  | "regex_flags"
  | "regex_pattern"
  | "shorthand_property_identifier"
  | "shorthand_property_identifier_pattern"
  | "statement_identifier"
  | "string_fragment"
  | "super"
  | "this"
  | "true"
  | "undefined"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `declaration`: `class_declaration`, `function_declaration`, `generator_function_declaration`, `lexical_declaration`, `using_declaration`, `variable_declaration` */
  export type Declaration =
    | "class_declaration"
    | "function_declaration"
    | "generator_function_declaration"
    | "lexical_declaration"
    | "using_declaration"
    | "variable_declaration";
  /** `expression`: `assignment_expression`, `augmented_assignment_expression`, `await_expression`, `binary_expression`, `jsx_element`, `jsx_self_closing_element`, … */
  export type Expression =
    | "assignment_expression"
    | "augmented_assignment_expression"
    | "await_expression"
    | "binary_expression"
    | "jsx_element"
    | "jsx_self_closing_element"
    | "new_expression"
    | Kind.PrimaryExpression
    | "ternary_expression"
    | "unary_expression"
    | "update_expression"
    | "yield_expression";
  /** `pattern`: `array_pattern`, `identifier`, `member_expression`, `object_pattern`, `rest_pattern`, `subscript_expression`, … */
  export type Pattern =
    | "array_pattern"
    | "identifier"
    | "member_expression"
    | "object_pattern"
    | "rest_pattern"
    | "subscript_expression"
    | "undefined";
  /** `primary_expression`: `array`, `arrow_function`, `call_expression`, `class`, `false`, `function_expression`, … */
  export type PrimaryExpression =
    | "array"
    | "arrow_function"
    | "call_expression"
    | "class"
    | "false"
    | "function_expression"
    | "generator_function"
    | "identifier"
    | "member_expression"
    | "meta_property"
    | "null"
    | "number"
    | "object"
    | "parenthesized_expression"
    | "regex"
    | "string"
    | "subscript_expression"
    | "super"
    | "template_string"
    | "this"
    | "true"
    | "undefined";
  /** `statement`: `break_statement`, `continue_statement`, `debugger_statement`, `class_declaration`, `function_declaration`, `generator_function_declaration`, … */
  export type Statement =
    | "break_statement"
    | "continue_statement"
    | "debugger_statement"
    | Kind.Declaration
    | "do_statement"
    | "empty_statement"
    | "export_statement"
    | "expression_statement"
    | "for_in_statement"
    | "for_statement"
    | "if_statement"
    | "import_statement"
    | "labeled_statement"
    | "return_statement"
    | "statement_block"
    | "switch_statement"
    | "throw_statement"
    | "try_statement"
    | "while_statement"
    | "with_statement";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.arguments()`: a `arguments`.
   *
   * ```text
   * ( [[expression | spread_element] [, [expression | spread_element]…]] )
   * ```
   */
  export interface Arguments {
    /** The children, in order. Each is one of `expression`, `spread_element` */
    children?: (Child<Kind.Expression | "spread_element"> | Leaf | string)[];
  }
  /**
   * The input of `b.array()`: a `array`.
   *
   * ```text
   * [ [[expression | spread_element] [, [expression | spread_element]…]] ]
   * ```
   */
  export interface Array {
    /** The children, in order. Each is one of `expression`, `spread_element` */
    children?: (Child<Kind.Expression | "spread_element"> | Leaf | string)[];
  }
  /**
   * The input of `b.arrayPattern()`: a `array_pattern`.
   *
   * ```text
   * [ [[pattern | assignment_pattern] [, [pattern | assignment_pattern]…]] ]
   * ```
   */
  export interface ArrayPattern {
    /** The children, in order. Each is one of `assignment_pattern`, `pattern` */
    children?: (Child<"assignment_pattern" | Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.arrowFunction()`: a `arrow_function`.
   *
   * ```text
   * [async] (‹parameter› | ‹parameters›) => ‹body›
   * ```
   */
  export interface ArrowFunction {
    /** One of `expression`, `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<Kind.Expression | "statement_block"> | Leaf | string;
    /** `identifier` */
    parameter?: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.assignmentExpression()`: a `assignment_expression`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   */
  export interface AssignmentExpression {
    /** One of `array_pattern`, `identifier`, `member_expression`, `object_pattern`, `parenthesized_expression`, `expression`, …. Leave it out for an empty `array_pattern`. */
    left?:
      | Child<
          | "array_pattern"
          | "identifier"
          | "member_expression"
          | "object_pattern"
          | "parenthesized_expression"
          | Kind.Expression
          | "sequence_expression"
          | "subscript_expression"
          | "undefined"
        >
      | Leaf
      | string;
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.assignmentPattern()`: a `assignment_pattern`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   */
  export interface AssignmentPattern {
    /** `pattern` */
    left: Child<Kind.Pattern> | Leaf | string;
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.augmentedAssignmentExpression()`: a `augmented_assignment_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface AugmentedAssignmentExpression {
    /** One of `identifier`, `member_expression`, `parenthesized_expression`, `expression`, `sequence_expression`, `subscript_expression` */
    left:
      | Child<
          | "identifier"
          | "member_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "sequence_expression"
          | "subscript_expression"
        >
      | Leaf
      | string;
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
      | ">>>="
      | "??="
      | "^="
      | "|="
      | "||=";
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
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
   * The input of `b.binaryExpression()`: a `binary_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface BinaryExpression {
    /** One of `expression`, `private_property_identifier` */
    left: Child<Kind.Expression | "private_property_identifier"> | Leaf | string;
    /** `!=`, `!==`, `%`, `&`, `&&`, `*`, … */
    operator:
      | "!="
      | "!=="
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
      | "=="
      | "==="
      | ">"
      | ">="
      | ">>"
      | ">>>"
      | "??"
      | "^"
      | "in"
      | "instanceof"
      | "|"
      | "||";
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.breakStatement()`: a `break_statement`.
   *
   * ```text
   * break [‹label›] ;
   * ```
   */
  export interface BreakStatement {
    /** `statement_identifier` */
    label?: Child<"statement_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.callExpression()`: a `call_expression`.
   *
   * ```text
   * (‹function› ‹arguments› | ‹function› ‹optionalChain› ‹arguments›)
   * ```
   */
  export interface CallExpression {
    /** One of `arguments`, `template_string`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments" | "template_string">;
    /** One of `expression`, `import` */
    function: Child<Kind.Expression | "import"> | Leaf | string;
    /** `optional_chain` */
    optionalChain?: Child<"optional_chain"> | Leaf | string;
  }
  /**
   * The input of `b.catchClause()`: a `catch_clause`.
   *
   * ```text
   * catch [ ‹parameter› ] ‹body›
   * ```
   */
  export interface CatchClause {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** One of `array_pattern`, `identifier`, `object_pattern`. Leave it out for an empty `array_pattern`. */
    parameter?: Child<"array_pattern" | "identifier" | "object_pattern"> | Leaf | string;
  }
  /**
   * The input of `b.class()`: a `class`.
   *
   * ```text
   * [‹decorator›…] class [‹name›] [class_heritage] ‹body›
   * ```
   */
  export interface Class {
    /** `class_body`. Leave it out for an empty `class_body`. */
    body?: Child<"class_body">;
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `class_heritage` */
    children?: Child<"class_heritage">[];
  }
  /**
   * The input of `b.classBody()`: a `class_body`.
   *
   * ```text
   * { [(‹member› [;] | ‹member› ; | ‹member› | ;)…] }
   * ```
   */
  export interface ClassBody {
    /** One of `class_static_block`, `field_definition`, `method_definition` */
    member?: Many<Child<"class_static_block" | "field_definition" | "method_definition">>;
  }
  /**
   * The input of `b.classDeclaration()`: a `class_declaration`.
   *
   * ```text
   * [‹decorator›…] class ‹name› [class_heritage] ‹body›
   * ```
   */
  export interface ClassDeclaration {
    /** `class_body`. Leave it out for an empty `class_body`. */
    body?: Child<"class_body">;
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `class_heritage` */
    children?: Child<"class_heritage">[];
  }
  /**
   * The input of `b.classHeritage()`: a `class_heritage`.
   *
   * ```text
   * extends expression
   * ```
   */
  export interface ClassHeritage {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.classStaticBlock()`: a `class_static_block`.
   *
   * ```text
   * static ‹body›
   * ```
   */
  export interface ClassStaticBlock {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
  }
  /**
   * The input of `b.computedPropertyName()`: a `computed_property_name`.
   *
   * ```text
   * [ expression ]
   * ```
   */
  export interface ComputedPropertyName {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.continueStatement()`: a `continue_statement`.
   *
   * ```text
   * continue [‹label›] ;
   * ```
   */
  export interface ContinueStatement {
    /** `statement_identifier` */
    label?: Child<"statement_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.decorator()`: a `decorator`.
   *
   * ```text
   * @ (identifier | member_expression | call_expression)
   * ```
   */
  export interface Decorator {
    /** The children, in order. Each is one of `call_expression`, `identifier`, `member_expression` */
    children: (Child<"call_expression" | "identifier" | "member_expression"> | Leaf | string)[];
  }
  /**
   * The input of `b.doStatement()`: a `do_statement`.
   *
   * ```text
   * do ‹body› while ‹condition› [;]
   * ```
   */
  export interface DoStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** One of `parenthesized_expression`, `expression`, `sequence_expression` */
    condition:
      | Child<"parenthesized_expression" | Kind.Expression | "sequence_expression">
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
   * The input of `b.exportClause()`: a `export_clause`.
   *
   * ```text
   * { [export_specifier [, export_specifier…]] [,] }
   * ```
   */
  export interface ExportClause {
    /** The children, in order. Each is `export_specifier` */
    children?: Child<"export_specifier">[];
  }
  /**
   * The input of `b.exportSpecifier()`: a `export_specifier`.
   *
   * ```text
   * ‹name› [as ‹alias›]
   * ```
   */
  export interface ExportSpecifier {
    /** One of `identifier`, `string`, or `default` */
    alias?: Child<"identifier" | "string"> | Leaf | string | "default";
    /** One of `identifier`, `string`, or `default` */
    name: Child<"identifier" | "string"> | Leaf | string | "default";
  }
  /**
   * The input of `b.exportStatement()`: a `export_statement`.
   *
   * ```text
   * (export (* from ‹source› | namespace_export from ‹source› | export_clause from ‹source› | export_clause) ; | [‹decorator›…] export (‹declar…
   * ```
   */
  export interface ExportStatement {
    /** `declaration` */
    declaration?: Child<Kind.Declaration>;
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** `string` */
    source?: Child<"string">;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `export_clause`, `namespace_export` */
    children?: Child<"export_clause" | "namespace_export">[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
    /** Prints the `export` keyword. */
    export?: boolean;
    /** Prints the `from` keyword. */
    from?: boolean;
  }
  /**
   * The input of `b.expressionStatement()`: a `expression_statement`.
   *
   * ```text
   * (expression | sequence_expression) ;
   * ```
   */
  export interface ExpressionStatement {
    /** The children, in order. Each is one of `expression`, `sequence_expression` */
    children: (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[];
  }
  /**
   * The input of `b.fieldDefinition()`: a `field_definition`.
   *
   * ```text
   * [‹decorator›…] [static] ‹property› [= ‹value›]
   * ```
   */
  export interface FieldDefinition {
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** One of `computed_property_name`, `number`, `private_property_identifier`, `property_identifier`, `string` */
    property:
      | Child<
          | "computed_property_name"
          | "number"
          | "private_property_identifier"
          | "property_identifier"
          | "string"
        >
      | Leaf
      | string;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** Prints the `static` keyword. */
    static?: boolean;
  }
  /**
   * The input of `b.finallyClause()`: a `finally_clause`.
   *
   * ```text
   * finally ‹body›
   * ```
   */
  export interface FinallyClause {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
  }
  /**
   * The input of `b.forInStatement()`: a `for_in_statement`.
   *
   * ```text
   * for [await] ( (‹left› | ‹kind› ‹left› [= ‹value›] | ‹kind› ‹left›) ‹operator› ‹right› ) ‹body›
   * ```
   */
  export interface ForInStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `await`, `const`, `let`, `using`, `var` */
    kind?: Many<"await" | "const" | "let" | "using" | "var">;
    /** One of `array_pattern`, `identifier`, `member_expression`, `object_pattern`, `parenthesized_expression`, `expression`, …. Leave it out for an empty `array_pattern`. */
    left?:
      | Child<
          | "array_pattern"
          | "identifier"
          | "member_expression"
          | "object_pattern"
          | "parenthesized_expression"
          | Kind.Expression
          | "sequence_expression"
          | "subscript_expression"
          | "undefined"
        >
      | Leaf
      | string;
    /** `in`, `of` */
    operator: "in" | "of";
    /** One of `expression`, `sequence_expression` */
    right: Child<Kind.Expression | "sequence_expression"> | Leaf | string;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** Prints the `await` keyword. */
    await?: boolean;
  }
  /**
   * The input of `b.forStatement()`: a `for_statement`.
   *
   * ```text
   * for ( (‹initializer› | ‹initializer› ;) ‹condition› [‹increment›] ) ‹body›
   * ```
   */
  export interface ForStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** One of `empty_statement`, `expression`, `sequence_expression`, or `;` */
    condition: Many<
      Child<"empty_statement" | Kind.Expression | "sequence_expression"> | Leaf | string | ";"
    >;
    /** One of `expression`, `sequence_expression` */
    increment?: Child<Kind.Expression | "sequence_expression"> | Leaf | string;
    /** One of `empty_statement`, `expression`, `lexical_declaration`, `sequence_expression`, `variable_declaration` */
    initializer:
      | Child<
          | "empty_statement"
          | Kind.Expression
          | "lexical_declaration"
          | "sequence_expression"
          | "variable_declaration"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.formalParameters()`: a `formal_parameters`.
   *
   * ```text
   * ( [(pattern | assignment_pattern) [, (pattern | assignment_pattern)…] [,]] )
   * ```
   */
  export interface FormalParameters {
    /** The children, in order. Each is one of `assignment_pattern`, `pattern` */
    children?: (Child<"assignment_pattern" | Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.functionDeclaration()`: a `function_declaration`.
   *
   * ```text
   * [async] function ‹name› ‹parameters› ‹body›
   * ```
   */
  export interface FunctionDeclaration {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.functionExpression()`: a `function_expression`.
   *
   * ```text
   * [async] function [‹name›] ‹parameters› ‹body›
   * ```
   */
  export interface FunctionExpression {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.generatorFunction()`: a `generator_function`.
   *
   * ```text
   * [async] function * [‹name›] ‹parameters› ‹body›
   * ```
   */
  export interface GeneratorFunction {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.generatorFunctionDeclaration()`: a `generator_function_declaration`.
   *
   * ```text
   * [async] function * ‹name› ‹parameters› ‹body›
   * ```
   */
  export interface GeneratorFunctionDeclaration {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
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
    /** One of `parenthesized_expression`, `expression`, `sequence_expression` */
    condition:
      | Child<"parenthesized_expression" | Kind.Expression | "sequence_expression">
      | Leaf
      | string;
    /** `statement` */
    consequence: Child<Kind.Statement> | Leaf | string;
  }
  /**
   * The input of `b.importAttribute()`: a `import_attribute`.
   *
   * ```text
   * with object
   * ```
   */
  export interface ImportAttribute {
    /** The children, in order. Each is `object` */
    children?: Child<"object">[];
  }
  /**
   * The input of `b.importClause()`: a `import_clause`.
   *
   * ```text
   * (namespace_import | named_imports | identifier [, (namespace_import | named_imports)])
   * ```
   */
  export interface ImportClause {
    /** The children, in order. Each is one of `identifier`, `named_imports`, `namespace_import` */
    children?: (Child<"identifier" | "named_imports" | "namespace_import"> | Leaf | string)[];
  }
  /**
   * The input of `b.importSpecifier()`: a `import_specifier`.
   *
   * ```text
   * (‹name› | ‹name› as ‹alias›)
   * ```
   */
  export interface ImportSpecifier {
    /** `identifier` */
    alias?: Child<"identifier"> | Leaf | string;
    /** One of `identifier`, `string`, or `default` */
    name: Child<"identifier" | "string"> | Leaf | string | "default";
  }
  /**
   * The input of `b.importStatement()`: a `import_statement`.
   *
   * ```text
   * import (import_clause from ‹source› | ‹source›) [import_attribute] ;
   * ```
   */
  export interface ImportStatement {
    /** `string` */
    source: Child<"string">;
    /** The children, in order. Each is one of `import_attribute`, `import_clause` */
    children?: Child<"import_attribute" | "import_clause">[];
  }
  /**
   * The input of `b.jsxAttribute()`: a `jsx_attribute`.
   *
   * ```text
   * (property_identifier | jsx_namespace_name) [= (string | jsx_expression | (jsx_element | jsx_self_closing_element))]
   * ```
   */
  export interface JsxAttribute {
    /** The children, in order. Each is one of `jsx_element`, `jsx_expression`, `jsx_namespace_name`, `jsx_self_closing_element`, `property_identifier`, `string` */
    children?: (
      | Child<
          | "jsx_element"
          | "jsx_expression"
          | "jsx_namespace_name"
          | "jsx_self_closing_element"
          | "property_identifier"
          | "string"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.jsxClosingElement()`: a `jsx_closing_element`.
   *
   * ```text
   * </ [‹name›] >
   * ```
   */
  export interface JsxClosingElement {
    /** One of `identifier`, `jsx_namespace_name`, `member_expression` */
    name?: Child<"identifier" | "jsx_namespace_name" | "member_expression"> | Leaf | string;
  }
  /**
   * The input of `b.jsxElement()`: a `jsx_element`.
   *
   * ```text
   * ‹openTag› [(html_character_reference | (jsx_element | jsx_self_closing_element) | jsx_expression)…] ‹closeTag›
   * ```
   */
  export interface JsxElement {
    /** `jsx_closing_element` */
    closeTag: Child<"jsx_closing_element">;
    /** `jsx_opening_element`. Leave it out for an empty `jsx_opening_element`. */
    openTag?: Child<"jsx_opening_element">;
    /** The children, in order. Each is one of `html_character_reference`, `jsx_element`, `jsx_expression`, `jsx_self_closing_element`, `jsx_text` */
    children?: (
      | Child<
          | "html_character_reference"
          | "jsx_element"
          | "jsx_expression"
          | "jsx_self_closing_element"
          | "jsx_text"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.jsxExpression()`: a `jsx_expression`.
   *
   * ```text
   * { [expression | sequence_expression | spread_element] }
   * ```
   */
  export interface JsxExpression {
    /** The children, in order. Each is one of `expression`, `sequence_expression`, `spread_element` */
    children?: (
      | Child<Kind.Expression | "sequence_expression" | "spread_element">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.jsxNamespaceName()`: a `jsx_namespace_name`.
   *
   * ```text
   * identifier : identifier
   * ```
   */
  export interface JsxNamespaceName {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.jsxOpeningElement()`: a `jsx_opening_element`.
   *
   * ```text
   * < [‹name› [‹attribute›…]] >
   * ```
   */
  export interface JsxOpeningElement {
    /** One of `jsx_attribute`, `jsx_expression`. Leave it out for an empty `jsx_expression`. */
    attribute?: Many<Child<"jsx_attribute" | "jsx_expression">>;
    /** One of `identifier`, `jsx_namespace_name`, `member_expression` */
    name?: Child<"identifier" | "jsx_namespace_name" | "member_expression"> | Leaf | string;
  }
  /**
   * The input of `b.jsxSelfClosingElement()`: a `jsx_self_closing_element`.
   *
   * ```text
   * < ‹name› [‹attribute›…] />
   * ```
   */
  export interface JsxSelfClosingElement {
    /** One of `jsx_attribute`, `jsx_expression`. Leave it out for an empty `jsx_expression`. */
    attribute?: Many<Child<"jsx_attribute" | "jsx_expression">>;
    /** One of `identifier`, `jsx_namespace_name`, `member_expression` */
    name: Child<"identifier" | "jsx_namespace_name" | "member_expression"> | Leaf | string;
  }
  /**
   * The input of `b.labeledStatement()`: a `labeled_statement`.
   *
   * ```text
   * ‹label› : ‹body›
   * ```
   */
  export interface LabeledStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** `statement_identifier` */
    label: Child<"statement_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.lexicalDeclaration()`: a `lexical_declaration`.
   *
   * ```text
   * ‹kind› variable_declarator [, variable_declarator…] ;
   * ```
   */
  export interface LexicalDeclaration {
    /** `const`, `let` */
    kind: "const" | "let";
    /** The children, in order. Each is `variable_declarator` */
    children: Child<"variable_declarator">[];
  }
  /**
   * The input of `b.memberExpression()`: a `member_expression`.
   *
   * ```text
   * ‹object› (. | ‹optionalChain›) ‹property›
   * ```
   */
  export interface MemberExpression {
    /** One of `expression`, `import` */
    object: Child<Kind.Expression | "import"> | Leaf | string;
    /** `optional_chain` */
    optionalChain?: Child<"optional_chain"> | Leaf | string;
    /** One of `private_property_identifier`, `property_identifier` */
    property: Child<"private_property_identifier" | "property_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.methodDefinition()`: a `method_definition`.
   *
   * ```text
   * [‹decorator›…] [static | static get] [async] [get | set | *] ‹name› ‹parameters› ‹body›
   * ```
   */
  export interface MethodDefinition {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** One of `computed_property_name`, `number`, `private_property_identifier`, `property_identifier`, `string` */
    name:
      | Child<
          | "computed_property_name"
          | "number"
          | "private_property_identifier"
          | "property_identifier"
          | "string"
        >
      | Leaf
      | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `async` keyword. */
    async?: boolean;
    /** Prints the `get` keyword. */
    get?: boolean;
    /** Prints the `set` keyword. */
    set?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
    /** Prints the `static get` keyword. */
    "static get"?: boolean;
  }
  /**
   * The input of `b.namedImports()`: a `named_imports`.
   *
   * ```text
   * { [import_specifier [, import_specifier…]] [,] }
   * ```
   */
  export interface NamedImports {
    /** The children, in order. Each is `import_specifier` */
    children?: Child<"import_specifier">[];
  }
  /**
   * The input of `b.namespaceExport()`: a `namespace_export`.
   *
   * ```text
   * * as (identifier | string | default)
   * ```
   */
  export interface NamespaceExport {
    /** The children, in order. Each is one of `identifier`, `string` */
    children?: (Child<"identifier" | "string"> | Leaf | string)[];
    /** Prints the `default` keyword. */
    default?: boolean;
  }
  /**
   * The input of `b.namespaceImport()`: a `namespace_import`.
   *
   * ```text
   * * as identifier
   * ```
   */
  export interface NamespaceImport {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.newExpression()`: a `new_expression`.
   *
   * ```text
   * new ‹constructor› [‹arguments›]
   * ```
   */
  export interface NewExpression {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments">;
    /** One of `new_expression`, `primary_expression` */
    constructor: Child<"new_expression" | Kind.PrimaryExpression> | Leaf | string;
  }
  /**
   * The input of `b.object()`: a `object`.
   *
   * ```text
   * { [[pair | spread_element | method_definition | shorthand_property_identifier] [, [pair | spread_element | method_definition | shorthand_pr…
   * ```
   */
  export interface Object {
    /** The children, in order. Each is one of `method_definition`, `pair`, `shorthand_property_identifier`, `spread_element` */
    children?: (
      | Child<"method_definition" | "pair" | "shorthand_property_identifier" | "spread_element">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.objectAssignmentPattern()`: a `object_assignment_pattern`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   */
  export interface ObjectAssignmentPattern {
    /** One of `array_pattern`, `object_pattern`, `shorthand_property_identifier_pattern`. Leave it out for an empty `array_pattern`. */
    left?:
      | Child<"array_pattern" | "object_pattern" | "shorthand_property_identifier_pattern">
      | Leaf
      | string;
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.objectPattern()`: a `object_pattern`.
   *
   * ```text
   * { [[pair_pattern | rest_pattern | object_assignment_pattern | shorthand_property_identifier_pattern] [, [pair_pattern | rest_pattern | obje…
   * ```
   */
  export interface ObjectPattern {
    /** The children, in order. Each is one of `object_assignment_pattern`, `pair_pattern`, `rest_pattern`, `shorthand_property_identifier_pattern` */
    children?: (
      | Child<
          | "object_assignment_pattern"
          | "pair_pattern"
          | "rest_pattern"
          | "shorthand_property_identifier_pattern"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.pair()`: a `pair`.
   *
   * ```text
   * ‹key› : ‹value›
   * ```
   */
  export interface Pair {
    /** One of `computed_property_name`, `number`, `private_property_identifier`, `property_identifier`, `string` */
    key:
      | Child<
          | "computed_property_name"
          | "number"
          | "private_property_identifier"
          | "property_identifier"
          | "string"
        >
      | Leaf
      | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.pairPattern()`: a `pair_pattern`.
   *
   * ```text
   * ‹key› : ‹value›
   * ```
   */
  export interface PairPattern {
    /** One of `computed_property_name`, `number`, `private_property_identifier`, `property_identifier`, `string` */
    key:
      | Child<
          | "computed_property_name"
          | "number"
          | "private_property_identifier"
          | "property_identifier"
          | "string"
        >
      | Leaf
      | string;
    /** One of `assignment_pattern`, `pattern` */
    value: Child<"assignment_pattern" | Kind.Pattern> | Leaf | string;
  }
  /**
   * The input of `b.parenthesizedExpression()`: a `parenthesized_expression`.
   *
   * ```text
   * ( (expression | sequence_expression) )
   * ```
   */
  export interface ParenthesizedExpression {
    /** The children, in order. Each is one of `expression`, `sequence_expression` */
    children: (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[];
  }
  /**
   * The input of `b.program()`: a `program`.
   *
   * ```text
   * [hash_bang_line] [statement…]
   * ```
   */
  export interface Program {
    /** The children, in order. Each is one of `hash_bang_line`, `statement` */
    children?: (Child<"hash_bang_line" | Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.regex()`: a `regex`.
   *
   * ```text
   * / ‹pattern› / [‹flags›]
   * ```
   */
  export interface Regex {
    /** `regex_flags` */
    flags?: Child<"regex_flags"> | Leaf | string;
    /** `regex_pattern` */
    pattern: Child<"regex_pattern"> | Leaf | string;
  }
  /**
   * The input of `b.restPattern()`: a `rest_pattern`.
   *
   * ```text
   * ... (member_expression | subscript_expression | (undefined | identifier) | identifier | (object_pattern | array_pattern))
   * ```
   */
  export interface RestPattern {
    /** The children, in order. Each is one of `array_pattern`, `identifier`, `member_expression`, `object_pattern`, `subscript_expression`, `undefined` */
    children?: (
      | Child<
          | "array_pattern"
          | "identifier"
          | "member_expression"
          | "object_pattern"
          | "subscript_expression"
          | "undefined"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.returnStatement()`: a `return_statement`.
   *
   * ```text
   * return [expression | sequence_expression] ;
   * ```
   */
  export interface ReturnStatement {
    /** The children, in order. Each is one of `expression`, `sequence_expression` */
    children?: (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[];
  }
  /**
   * The input of `b.sequenceExpression()`: a `sequence_expression`.
   *
   * ```text
   * expression [, expression…]
   * ```
   */
  export interface SequenceExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.spreadElement()`: a `spread_element`.
   *
   * ```text
   * ... expression
   * ```
   */
  export interface SpreadElement {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.statementBlock()`: a `statement_block`.
   *
   * ```text
   * { [statement…] }
   * ```
   */
  export interface StatementBlock {
    /** The children, in order. Each is `statement` */
    children?: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.subscriptExpression()`: a `subscript_expression`.
   *
   * ```text
   * ‹object› [‹optionalChain›] [ ‹index› ]
   * ```
   */
  export interface SubscriptExpression {
    /** One of `expression`, `sequence_expression` */
    index: Child<Kind.Expression | "sequence_expression"> | Leaf | string;
    /** `expression` */
    object: Child<Kind.Expression> | Leaf | string;
    /** `optional_chain` */
    optionalChain?: Child<"optional_chain"> | Leaf | string;
  }
  /**
   * The input of `b.switchBody()`: a `switch_body`.
   *
   * ```text
   * { [(switch_case | switch_default)…] }
   * ```
   */
  export interface SwitchBody {
    /** The children, in order. Each is one of `switch_case`, `switch_default` */
    children?: Child<"switch_case" | "switch_default">[];
  }
  /**
   * The input of `b.switchCase()`: a `switch_case`.
   *
   * ```text
   * case ‹value› : ‹body›
   * ```
   */
  export interface SwitchCase {
    /** `statement` */
    body?: Many<Child<Kind.Statement> | Leaf | string>;
    /** One of `expression`, `sequence_expression` */
    value: Child<Kind.Expression | "sequence_expression"> | Leaf | string;
  }
  /**
   * The input of `b.switchDefault()`: a `switch_default`.
   *
   * ```text
   * default : ‹body›
   * ```
   */
  export interface SwitchDefault {
    /** `statement` */
    body?: Many<Child<Kind.Statement> | Leaf | string>;
  }
  /**
   * The input of `b.switchStatement()`: a `switch_statement`.
   *
   * ```text
   * switch ‹value› ‹body›
   * ```
   */
  export interface SwitchStatement {
    /** `switch_body`. Leave it out for an empty `switch_body`. */
    body?: Child<"switch_body">;
    /** One of `parenthesized_expression`, `expression`, `sequence_expression` */
    value:
      | Child<"parenthesized_expression" | Kind.Expression | "sequence_expression">
      | Leaf
      | string;
  }
  /**
   * The input of `b.templateString()`: a `template_string`.
   *
   * ```text
   * ` [(string_fragment | template_substitution)…] `
   * ```
   */
  export interface TemplateString {
    /** The children, in order. Each is one of `escape_sequence`, `string_fragment`, `template_substitution` */
    children?: (
      | Child<"escape_sequence" | "string_fragment" | "template_substitution">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.templateSubstitution()`: a `template_substitution`.
   *
   * ```text
   * ${ (expression | sequence_expression) }
   * ```
   */
  export interface TemplateSubstitution {
    /** The children, in order. Each is one of `expression`, `sequence_expression` */
    children: (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[];
  }
  /**
   * The input of `b.ternaryExpression()`: a `ternary_expression`.
   *
   * ```text
   * ‹condition› ? ‹consequence› : ‹alternative›
   * ```
   */
  export interface TernaryExpression {
    /** `expression` */
    alternative: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    consequence: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.throwStatement()`: a `throw_statement`.
   *
   * ```text
   * throw (expression | sequence_expression) ;
   * ```
   */
  export interface ThrowStatement {
    /** The children, in order. Each is one of `expression`, `sequence_expression` */
    children: (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[];
  }
  /**
   * The input of `b.tryStatement()`: a `try_statement`.
   *
   * ```text
   * try ‹body› [‹handler›] [‹finalizer›]
   * ```
   */
  export interface TryStatement {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `finally_clause` */
    finalizer?: Child<"finally_clause">;
    /** `catch_clause` */
    handler?: Child<"catch_clause">;
  }
  /**
   * The input of `b.unaryExpression()`: a `unary_expression`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   */
  export interface UnaryExpression {
    /** `expression` */
    argument: Child<Kind.Expression> | Leaf | string;
    /** `!`, `+`, `-`, `delete`, `typeof`, `void`, … */
    operator: "!" | "+" | "-" | "delete" | "typeof" | "void" | "~";
  }
  /**
   * The input of `b.updateExpression()`: a `update_expression`.
   *
   * ```text
   * (‹argument› ‹operator› | ‹operator› ‹argument›)
   * ```
   */
  export interface UpdateExpression {
    /** `expression` */
    argument: Child<Kind.Expression> | Leaf | string;
    /** `++`, `--` */
    operator: "++" | "--";
  }
  /**
   * The input of `b.usingDeclaration()`: a `using_declaration`.
   *
   * ```text
   * ‹kind› variable_declarator [, variable_declarator…] ;
   * ```
   */
  export interface UsingDeclaration {
    /** `await`, `using` */
    kind: Many<"await" | "using">;
    /** The children, in order. Each is `variable_declarator` */
    children: Child<"variable_declarator">[];
  }
  /**
   * The input of `b.variableDeclaration()`: a `variable_declaration`.
   *
   * ```text
   * var variable_declarator [, variable_declarator…] ;
   * ```
   */
  export interface VariableDeclaration {
    /** The children, in order. Each is `variable_declarator` */
    children: Child<"variable_declarator">[];
  }
  /**
   * The input of `b.variableDeclarator()`: a `variable_declarator`.
   *
   * ```text
   * ‹name› [= ‹value›]
   * ```
   */
  export interface VariableDeclarator {
    /** One of `array_pattern`, `identifier`, `object_pattern`. Leave it out for an empty `array_pattern`. */
    name?: Child<"array_pattern" | "identifier" | "object_pattern"> | Leaf | string;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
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
    /** One of `parenthesized_expression`, `expression`, `sequence_expression` */
    condition:
      | Child<"parenthesized_expression" | Kind.Expression | "sequence_expression">
      | Leaf
      | string;
  }
  /**
   * The input of `b.withStatement()`: a `with_statement`.
   *
   * ```text
   * with ‹object› ‹body›
   * ```
   */
  export interface WithStatement {
    /** `statement` */
    body: Child<Kind.Statement> | Leaf | string;
    /** One of `parenthesized_expression`, `expression`, `sequence_expression` */
    object:
      | Child<"parenthesized_expression" | Kind.Expression | "sequence_expression">
      | Leaf
      | string;
  }
  /**
   * The input of `b.yieldExpression()`: a `yield_expression`.
   *
   * ```text
   * yield (* expression | [expression])
   * ```
   */
  export interface YieldExpression {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `arguments`.
   *
   * ```text
   * ( [[expression | spread_element] [, [expression | spread_element]…]] )
   * ```
   *
   * Optional: `children`.
   */
  arguments(
    input?: Input.Arguments | (Child<Kind.Expression | "spread_element"> | Leaf | string)[],
  ): Built<"arguments">;
  /**
   * Builds a `array`.
   *
   * ```text
   * [ [[expression | spread_element] [, [expression | spread_element]…]] ]
   * ```
   *
   * Optional: `children`.
   */
  array(
    input?: Input.Array | (Child<Kind.Expression | "spread_element"> | Leaf | string)[],
  ): Built<"array">;
  /**
   * Builds a `array_pattern`.
   *
   * ```text
   * [ [[pattern | assignment_pattern] [, [pattern | assignment_pattern]…]] ]
   * ```
   *
   * Optional: `children`.
   */
  arrayPattern(
    input?: Input.ArrayPattern | (Child<"assignment_pattern" | Kind.Pattern> | Leaf | string)[],
  ): Built<"array_pattern">;
  /**
   * Builds a `arrow_function`.
   *
   * ```text
   * [async] (‹parameter› | ‹parameters›) => ‹body›
   * ```
   *
   * Optional: `body`, `parameter`, `parameters`.
   * Keywords: `async`.
   */
  arrowFunction(input?: Input.ArrowFunction): Built<"arrow_function">;
  /**
   * Builds a `assignment_expression`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   *
   * Required: `right`.
   * Optional: `left`.
   */
  assignmentExpression(input: Input.AssignmentExpression): Built<"assignment_expression">;
  /**
   * Builds a `assignment_pattern`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   *
   * Required: `left`, `right`.
   */
  assignmentPattern(input: Input.AssignmentPattern): Built<"assignment_pattern">;
  /**
   * Builds a `augmented_assignment_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  augmentedAssignmentExpression(
    input: Input.AugmentedAssignmentExpression,
  ): Built<"augmented_assignment_expression">;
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
   * Builds a `break_statement`.
   *
   * ```text
   * break [‹label›] ;
   * ```
   *
   * Optional: `label`.
   */
  breakStatement(input?: Input.BreakStatement): Built<"break_statement">;
  /**
   * Builds a `call_expression`.
   *
   * ```text
   * (‹function› ‹arguments› | ‹function› ‹optionalChain› ‹arguments›)
   * ```
   *
   * Required: `function`.
   * Optional: `arguments`, `optionalChain`.
   */
  callExpression(input: Input.CallExpression): Built<"call_expression">;
  /**
   * Builds a `catch_clause`.
   *
   * ```text
   * catch [ ‹parameter› ] ‹body›
   * ```
   *
   * Optional: `body`, `parameter`.
   */
  catchClause(input?: Input.CatchClause): Built<"catch_clause">;
  /**
   * Builds a `class`.
   *
   * ```text
   * [‹decorator›…] class [‹name›] [class_heritage] ‹body›
   * ```
   *
   * Optional: `body`, `decorator`, `name`, `children`.
   */
  class(input?: Input.Class | Child<"class_heritage">[]): Built<"class">;
  /**
   * Builds a `class_body`.
   *
   * ```text
   * { [(‹member› [;] | ‹member› ; | ‹member› | ;)…] }
   * ```
   *
   * Optional: `member`.
   */
  classBody(input?: Input.ClassBody): Built<"class_body">;
  /**
   * Builds a `class_declaration`.
   *
   * ```text
   * [‹decorator›…] class ‹name› [class_heritage] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `decorator`, `children`.
   */
  classDeclaration(input: Input.ClassDeclaration): Built<"class_declaration">;
  /**
   * Builds a `class_heritage`.
   *
   * ```text
   * extends expression
   * ```
   *
   * Required: `children`.
   */
  classHeritage(
    input: Input.ClassHeritage | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"class_heritage">;
  /**
   * Builds a `class_static_block`.
   *
   * ```text
   * static ‹body›
   * ```
   *
   * Optional: `body`.
   */
  classStaticBlock(input?: Input.ClassStaticBlock): Built<"class_static_block">;
  /**
   * Builds a `computed_property_name`.
   *
   * ```text
   * [ expression ]
   * ```
   *
   * Required: `children`.
   */
  computedPropertyName(
    input: Input.ComputedPropertyName | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"computed_property_name">;
  /**
   * Builds a `continue_statement`.
   *
   * ```text
   * continue [‹label›] ;
   * ```
   *
   * Optional: `label`.
   */
  continueStatement(input?: Input.ContinueStatement): Built<"continue_statement">;
  /**
   * A `debugger_statement`, from its text.
   *
   * ```text
   * debugger ;
   * ```
   */
  debuggerStatement(text?: string): Built<"debugger_statement">;
  /**
   * Builds a `decorator`.
   *
   * ```text
   * @ (identifier | member_expression | call_expression)
   * ```
   *
   * Required: `children`.
   */
  decorator(
    input:
      | Input.Decorator
      | (Child<"call_expression" | "identifier" | "member_expression"> | Leaf | string)[],
  ): Built<"decorator">;
  /**
   * Builds a `do_statement`.
   *
   * ```text
   * do ‹body› while ‹condition› [;]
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
   * A `empty_statement`, from its text.
   *
   * ```text
   * ;
   * ```
   */
  emptyStatement(text?: string): Built<"empty_statement">;
  /**
   * Builds a `export_clause`.
   *
   * ```text
   * { [export_specifier [, export_specifier…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  exportClause(input?: Input.ExportClause | Child<"export_specifier">[]): Built<"export_clause">;
  /**
   * Builds a `export_specifier`.
   *
   * ```text
   * ‹name› [as ‹alias›]
   * ```
   *
   * Required: `name`.
   * Optional: `alias`.
   */
  exportSpecifier(input: Input.ExportSpecifier): Built<"export_specifier">;
  /**
   * Builds a `export_statement`.
   *
   * ```text
   * (export (* from ‹source› | namespace_export from ‹source› | export_clause from ‹source› | export_clause) ; | [‹decorator›…] export (‹declar…
   * ```
   *
   * Optional: `declaration`, `decorator`, `source`, `value`, `children`.
   * Keywords: `*`, `default`, `export`, `from`.
   */
  exportStatement(
    input?: Input.ExportStatement | Child<"export_clause" | "namespace_export">[],
  ): Built<"export_statement">;
  /**
   * Builds a `expression_statement`.
   *
   * ```text
   * (expression | sequence_expression) ;
   * ```
   *
   * Required: `children`.
   */
  expressionStatement(
    input:
      | Input.ExpressionStatement
      | (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[],
  ): Built<"expression_statement">;
  /**
   * Builds a `field_definition`.
   *
   * ```text
   * [‹decorator›…] [static] ‹property› [= ‹value›]
   * ```
   *
   * Required: `property`.
   * Optional: `decorator`, `value`.
   * Keywords: `static`.
   */
  fieldDefinition(input: Input.FieldDefinition): Built<"field_definition">;
  /**
   * Builds a `finally_clause`.
   *
   * ```text
   * finally ‹body›
   * ```
   *
   * Optional: `body`.
   */
  finallyClause(input?: Input.FinallyClause): Built<"finally_clause">;
  /**
   * Builds a `for_in_statement`.
   *
   * ```text
   * for [await] ( (‹left› | ‹kind› ‹left› [= ‹value›] | ‹kind› ‹left›) ‹operator› ‹right› ) ‹body›
   * ```
   *
   * Required: `body`, `operator`, `right`.
   * Optional: `kind`, `left`, `value`.
   * Keywords: `await`.
   */
  forInStatement(input: Input.ForInStatement): Built<"for_in_statement">;
  /**
   * Builds a `for_statement`.
   *
   * ```text
   * for ( (‹initializer› | ‹initializer› ;) ‹condition› [‹increment›] ) ‹body›
   * ```
   *
   * Required: `body`, `condition`, `initializer`.
   * Optional: `increment`.
   */
  forStatement(input: Input.ForStatement): Built<"for_statement">;
  /**
   * Builds a `formal_parameters`.
   *
   * ```text
   * ( [(pattern | assignment_pattern) [, (pattern | assignment_pattern)…] [,]] )
   * ```
   *
   * Optional: `children`.
   */
  formalParameters(
    input?: Input.FormalParameters | (Child<"assignment_pattern" | Kind.Pattern> | Leaf | string)[],
  ): Built<"formal_parameters">;
  /**
   * Builds a `function_declaration`.
   *
   * ```text
   * [async] function ‹name› ‹parameters› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`.
   * Keywords: `async`.
   */
  functionDeclaration(input: Input.FunctionDeclaration): Built<"function_declaration">;
  /**
   * Builds a `function_expression`.
   *
   * ```text
   * [async] function [‹name›] ‹parameters› ‹body›
   * ```
   *
   * Optional: `body`, `name`, `parameters`.
   * Keywords: `async`.
   */
  functionExpression(input?: Input.FunctionExpression): Built<"function_expression">;
  /**
   * Builds a `generator_function`.
   *
   * ```text
   * [async] function * [‹name›] ‹parameters› ‹body›
   * ```
   *
   * Optional: `body`, `name`, `parameters`.
   * Keywords: `async`.
   */
  generatorFunction(input?: Input.GeneratorFunction): Built<"generator_function">;
  /**
   * Builds a `generator_function_declaration`.
   *
   * ```text
   * [async] function * ‹name› ‹parameters› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`.
   * Keywords: `async`.
   */
  generatorFunctionDeclaration(
    input: Input.GeneratorFunctionDeclaration,
  ): Built<"generator_function_declaration">;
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
  /** A `import`, from its text. */
  import(text?: string): Built<"import">;
  /**
   * Builds a `import_attribute`.
   *
   * ```text
   * with object
   * ```
   *
   * Optional: `children`.
   */
  importAttribute(input?: Input.ImportAttribute | Child<"object">[]): Built<"import_attribute">;
  /**
   * Builds a `import_clause`.
   *
   * ```text
   * (namespace_import | named_imports | identifier [, (namespace_import | named_imports)])
   * ```
   *
   * Optional: `children`.
   */
  importClause(
    input?:
      | Input.ImportClause
      | (Child<"identifier" | "named_imports" | "namespace_import"> | Leaf | string)[],
  ): Built<"import_clause">;
  /**
   * Builds a `import_specifier`.
   *
   * ```text
   * (‹name› | ‹name› as ‹alias›)
   * ```
   *
   * Required: `name`.
   * Optional: `alias`.
   */
  importSpecifier(input: Input.ImportSpecifier): Built<"import_specifier">;
  /**
   * Builds a `import_statement`.
   *
   * ```text
   * import (import_clause from ‹source› | ‹source›) [import_attribute] ;
   * ```
   *
   * Required: `source`.
   * Optional: `children`.
   */
  importStatement(input: Input.ImportStatement): Built<"import_statement">;
  /**
   * Builds a `jsx_attribute`.
   *
   * ```text
   * (property_identifier | jsx_namespace_name) [= (string | jsx_expression | (jsx_element | jsx_self_closing_element))]
   * ```
   *
   * Optional: `children`.
   */
  jsxAttribute(
    input?:
      | Input.JsxAttribute
      | (
          | Child<
              | "jsx_element"
              | "jsx_expression"
              | "jsx_namespace_name"
              | "jsx_self_closing_element"
              | "property_identifier"
              | "string"
            >
          | Leaf
          | string
        )[],
  ): Built<"jsx_attribute">;
  /**
   * Builds a `jsx_closing_element`.
   *
   * ```text
   * </ [‹name›] >
   * ```
   *
   * Optional: `name`.
   */
  jsxClosingElement(input?: Input.JsxClosingElement): Built<"jsx_closing_element">;
  /**
   * Builds a `jsx_element`.
   *
   * ```text
   * ‹openTag› [(html_character_reference | (jsx_element | jsx_self_closing_element) | jsx_expression)…] ‹closeTag›
   * ```
   *
   * Required: `closeTag`.
   * Optional: `openTag`, `children`.
   */
  jsxElement(input: Input.JsxElement): Built<"jsx_element">;
  /**
   * Builds a `jsx_expression`.
   *
   * ```text
   * { [expression | sequence_expression | spread_element] }
   * ```
   *
   * Optional: `children`.
   */
  jsxExpression(
    input?:
      | Input.JsxExpression
      | (Child<Kind.Expression | "sequence_expression" | "spread_element"> | Leaf | string)[],
  ): Built<"jsx_expression">;
  /**
   * Builds a `jsx_namespace_name`.
   *
   * ```text
   * identifier : identifier
   * ```
   *
   * Required: `children`.
   */
  jsxNamespaceName(
    input: Input.JsxNamespaceName | (Child<"identifier"> | Leaf | string)[],
  ): Built<"jsx_namespace_name">;
  /**
   * Builds a `jsx_opening_element`.
   *
   * ```text
   * < [‹name› [‹attribute›…]] >
   * ```
   *
   * Optional: `attribute`, `name`.
   */
  jsxOpeningElement(input?: Input.JsxOpeningElement): Built<"jsx_opening_element">;
  /**
   * Builds a `jsx_self_closing_element`.
   *
   * ```text
   * < ‹name› [‹attribute›…] />
   * ```
   *
   * Required: `name`.
   * Optional: `attribute`.
   */
  jsxSelfClosingElement(input: Input.JsxSelfClosingElement): Built<"jsx_self_closing_element">;
  /**
   * Builds a `labeled_statement`.
   *
   * ```text
   * ‹label› : ‹body›
   * ```
   *
   * Required: `body`, `label`.
   */
  labeledStatement(input: Input.LabeledStatement): Built<"labeled_statement">;
  /**
   * Builds a `lexical_declaration`.
   *
   * ```text
   * ‹kind› variable_declarator [, variable_declarator…] ;
   * ```
   *
   * Required: `kind`, `children`.
   */
  lexicalDeclaration(input: Input.LexicalDeclaration): Built<"lexical_declaration">;
  /**
   * Builds a `member_expression`.
   *
   * ```text
   * ‹object› (. | ‹optionalChain›) ‹property›
   * ```
   *
   * Required: `object`, `property`.
   * Optional: `optionalChain`.
   */
  memberExpression(input: Input.MemberExpression): Built<"member_expression">;
  /**
   * A `meta_property`, from its text.
   *
   * ```text
   * (new . target | import . meta)
   * ```
   */
  metaProperty(text?: string): Built<"meta_property">;
  /**
   * Builds a `method_definition`.
   *
   * ```text
   * [‹decorator›…] [static | static get] [async] [get | set | *] ‹name› ‹parameters› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `decorator`, `parameters`.
   * Keywords: `*`, `async`, `get`, `set`, `static`, `static get`.
   */
  methodDefinition(input: Input.MethodDefinition): Built<"method_definition">;
  /**
   * Builds a `named_imports`.
   *
   * ```text
   * { [import_specifier [, import_specifier…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  namedImports(input?: Input.NamedImports | Child<"import_specifier">[]): Built<"named_imports">;
  /**
   * Builds a `namespace_export`.
   *
   * ```text
   * * as (identifier | string | default)
   * ```
   *
   * Optional: `children`.
   * Keywords: `default`.
   */
  namespaceExport(
    input?: Input.NamespaceExport | (Child<"identifier" | "string"> | Leaf | string)[],
  ): Built<"namespace_export">;
  /**
   * Builds a `namespace_import`.
   *
   * ```text
   * * as identifier
   * ```
   *
   * Required: `children`.
   */
  namespaceImport(
    input: Input.NamespaceImport | (Child<"identifier"> | Leaf | string)[],
  ): Built<"namespace_import">;
  /**
   * Builds a `new_expression`.
   *
   * ```text
   * new ‹constructor› [‹arguments›]
   * ```
   *
   * Required: `constructor`.
   * Optional: `arguments`.
   */
  newExpression(input: Input.NewExpression): Built<"new_expression">;
  /**
   * Builds a `object`.
   *
   * ```text
   * { [[pair | spread_element | method_definition | shorthand_property_identifier] [, [pair | spread_element | method_definition | shorthand_pr…
   * ```
   *
   * Optional: `children`.
   */
  object(
    input?:
      | Input.Object
      | (
          | Child<"method_definition" | "pair" | "shorthand_property_identifier" | "spread_element">
          | Leaf
          | string
        )[],
  ): Built<"object">;
  /**
   * Builds a `object_assignment_pattern`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   *
   * Required: `right`.
   * Optional: `left`.
   */
  objectAssignmentPattern(input: Input.ObjectAssignmentPattern): Built<"object_assignment_pattern">;
  /**
   * Builds a `object_pattern`.
   *
   * ```text
   * { [[pair_pattern | rest_pattern | object_assignment_pattern | shorthand_property_identifier_pattern] [, [pair_pattern | rest_pattern | obje…
   * ```
   *
   * Optional: `children`.
   */
  objectPattern(
    input?:
      | Input.ObjectPattern
      | (
          | Child<
              | "object_assignment_pattern"
              | "pair_pattern"
              | "rest_pattern"
              | "shorthand_property_identifier_pattern"
            >
          | Leaf
          | string
        )[],
  ): Built<"object_pattern">;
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
   * Builds a `pair_pattern`.
   *
   * ```text
   * ‹key› : ‹value›
   * ```
   *
   * Required: `key`, `value`.
   */
  pairPattern(input: Input.PairPattern): Built<"pair_pattern">;
  /**
   * Builds a `parenthesized_expression`.
   *
   * ```text
   * ( (expression | sequence_expression) )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedExpression(
    input:
      | Input.ParenthesizedExpression
      | (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[],
  ): Built<"parenthesized_expression">;
  /**
   * Builds a `program`.
   *
   * ```text
   * [hash_bang_line] [statement…]
   * ```
   *
   * Optional: `children`.
   */
  program(
    input?: Input.Program | (Child<"hash_bang_line" | Kind.Statement> | Leaf | string)[],
  ): Built<"program">;
  /**
   * Builds a `regex`.
   *
   * ```text
   * / ‹pattern› / [‹flags›]
   * ```
   *
   * Required: `pattern`.
   * Optional: `flags`.
   */
  regex(input: Input.Regex): Built<"regex">;
  /**
   * Builds a `rest_pattern`.
   *
   * ```text
   * ... (member_expression | subscript_expression | (undefined | identifier) | identifier | (object_pattern | array_pattern))
   * ```
   *
   * Optional: `children`.
   */
  restPattern(
    input?:
      | Input.RestPattern
      | (
          | Child<
              | "array_pattern"
              | "identifier"
              | "member_expression"
              | "object_pattern"
              | "subscript_expression"
              | "undefined"
            >
          | Leaf
          | string
        )[],
  ): Built<"rest_pattern">;
  /**
   * Builds a `return_statement`.
   *
   * ```text
   * return [expression | sequence_expression] ;
   * ```
   *
   * Optional: `children`.
   */
  returnStatement(
    input?:
      | Input.ReturnStatement
      | (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[],
  ): Built<"return_statement">;
  /**
   * Builds a `sequence_expression`.
   *
   * ```text
   * expression [, expression…]
   * ```
   *
   * Required: `children`.
   */
  sequenceExpression(
    input: Input.SequenceExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"sequence_expression">;
  /**
   * Builds a `spread_element`.
   *
   * ```text
   * ... expression
   * ```
   *
   * Required: `children`.
   */
  spreadElement(
    input: Input.SpreadElement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"spread_element">;
  /**
   * Builds a `statement_block`.
   *
   * ```text
   * { [statement…] }
   * ```
   *
   * Optional: `children`.
   */
  statementBlock(
    input?: Input.StatementBlock | (Child<Kind.Statement> | Leaf | string)[],
  ): Built<"statement_block">;
  /** A `string` literal holding `value`, escaped and quoted like the file's strings, or with `options.quote`. */
  string(value: string, options?: { quote?: string }): Built<"string">;
  /**
   * Builds a `subscript_expression`.
   *
   * ```text
   * ‹object› [‹optionalChain›] [ ‹index› ]
   * ```
   *
   * Required: `index`, `object`.
   * Optional: `optionalChain`.
   */
  subscriptExpression(input: Input.SubscriptExpression): Built<"subscript_expression">;
  /**
   * Builds a `switch_body`.
   *
   * ```text
   * { [(switch_case | switch_default)…] }
   * ```
   *
   * Optional: `children`.
   */
  switchBody(
    input?: Input.SwitchBody | Child<"switch_case" | "switch_default">[],
  ): Built<"switch_body">;
  /**
   * Builds a `switch_case`.
   *
   * ```text
   * case ‹value› : ‹body›
   * ```
   *
   * Required: `value`.
   * Optional: `body`.
   */
  switchCase(input: Input.SwitchCase): Built<"switch_case">;
  /**
   * Builds a `switch_default`.
   *
   * ```text
   * default : ‹body›
   * ```
   *
   * Optional: `body`.
   */
  switchDefault(input?: Input.SwitchDefault): Built<"switch_default">;
  /**
   * Builds a `switch_statement`.
   *
   * ```text
   * switch ‹value› ‹body›
   * ```
   *
   * Required: `value`.
   * Optional: `body`.
   */
  switchStatement(input: Input.SwitchStatement): Built<"switch_statement">;
  /**
   * Builds a `template_string`.
   *
   * ```text
   * ` [(string_fragment | template_substitution)…] `
   * ```
   *
   * Optional: `children`.
   */
  templateString(
    input?:
      | Input.TemplateString
      | (Child<"escape_sequence" | "string_fragment" | "template_substitution"> | Leaf | string)[],
  ): Built<"template_string">;
  /**
   * Builds a `template_substitution`.
   *
   * ```text
   * ${ (expression | sequence_expression) }
   * ```
   *
   * Required: `children`.
   */
  templateSubstitution(
    input:
      | Input.TemplateSubstitution
      | (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[],
  ): Built<"template_substitution">;
  /**
   * Builds a `ternary_expression`.
   *
   * ```text
   * ‹condition› ? ‹consequence› : ‹alternative›
   * ```
   *
   * Required: `alternative`, `condition`, `consequence`.
   */
  ternaryExpression(input: Input.TernaryExpression): Built<"ternary_expression">;
  /**
   * Builds a `throw_statement`.
   *
   * ```text
   * throw (expression | sequence_expression) ;
   * ```
   *
   * Required: `children`.
   */
  throwStatement(
    input:
      | Input.ThrowStatement
      | (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[],
  ): Built<"throw_statement">;
  /**
   * Builds a `try_statement`.
   *
   * ```text
   * try ‹body› [‹handler›] [‹finalizer›]
   * ```
   *
   * Optional: `body`, `finalizer`, `handler`.
   */
  tryStatement(input?: Input.TryStatement): Built<"try_statement">;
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
   * Builds a `update_expression`.
   *
   * ```text
   * (‹argument› ‹operator› | ‹operator› ‹argument›)
   * ```
   *
   * Required: `argument`, `operator`.
   */
  updateExpression(input: Input.UpdateExpression): Built<"update_expression">;
  /**
   * Builds a `using_declaration`.
   *
   * ```text
   * ‹kind› variable_declarator [, variable_declarator…] ;
   * ```
   *
   * Required: `kind`, `children`.
   */
  usingDeclaration(input: Input.UsingDeclaration): Built<"using_declaration">;
  /**
   * Builds a `variable_declaration`.
   *
   * ```text
   * var variable_declarator [, variable_declarator…] ;
   * ```
   *
   * Required: `children`.
   */
  variableDeclaration(
    input: Input.VariableDeclaration | Child<"variable_declarator">[],
  ): Built<"variable_declaration">;
  /**
   * Builds a `variable_declarator`.
   *
   * ```text
   * ‹name› [= ‹value›]
   * ```
   *
   * Optional: `name`, `value`.
   */
  variableDeclarator(input?: Input.VariableDeclarator): Built<"variable_declarator">;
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
   * Builds a `with_statement`.
   *
   * ```text
   * with ‹object› ‹body›
   * ```
   *
   * Required: `body`, `object`.
   */
  withStatement(input: Input.WithStatement): Built<"with_statement">;
  /**
   * Builds a `yield_expression`.
   *
   * ```text
   * yield (* expression | [expression])
   * ```
   *
   * Optional: `children`.
   * Keywords: `*`.
   */
  yieldExpression(
    input?: Input.YieldExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"yield_expression">;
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
   * A `hash_bang_line`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  hashBangLine(text?: string): Built<"hash_bang_line">;
  /**
   * A `html_character_reference`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  htmlCharacterReference(text?: string): Built<"html_character_reference">;
  /** A `html_comment`, from its text. */
  htmlComment(text?: string): Built<"html_comment">;
  /**
   * A `identifier`, from its text.
   *
   * ```text
   * ‹text› [‹text›…]
   * ```
   */
  identifier(text?: string): Built<"identifier">;
  /** A `jsx_text`, from its text. */
  jsxText(text?: string): Built<"jsx_text">;
  /** A `null`, from its text. */
  null(text?: string): Built<"null">;
  /**
   * A `number`, from its text.
   *
   * ```text
   * ((0x | 0X) ‹text› | ((0 | [0] ‹text› [[_] ‹text›]) . [‹text›] [(e | E) [- | +] ‹text›] | . ‹text› [(e | E) [- | +] ‹text›] | (0 | [0] ‹text…
   * ```
   */
  number(text?: string): Built<"number">;
  /**
   * A `optional_chain`, from its text.
   *
   * ```text
   * ?.
   * ```
   */
  optionalChain(text?: string): Built<"optional_chain">;
  /**
   * A `private_property_identifier`, from its text.
   *
   * ```text
   * # ‹text› [‹text›…]
   * ```
   */
  privatePropertyIdentifier(text?: string): Built<"private_property_identifier">;
  /**
   * A `property_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  propertyIdentifier(text?: string): Built<"property_identifier">;
  /**
   * A `regex_flags`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  regexFlags(text?: string): Built<"regex_flags">;
  /**
   * A `regex_pattern`, from its text.
   *
   * ```text
   * ([ [(\ ‹text› | ‹text›)…] ] | \ ‹text› | ‹text›)…
   * ```
   */
  regexPattern(text?: string): Built<"regex_pattern">;
  /**
   * A `shorthand_property_identifier`, from its text.
   *
   * ```text
   * (identifier | (get | set | async | await | static | export | let))
   * ```
   */
  shorthandPropertyIdentifier(text?: string): Built<"shorthand_property_identifier">;
  /**
   * A `shorthand_property_identifier_pattern`, from its text.
   *
   * ```text
   * (identifier | (get | set | async | await | static | export | let))
   * ```
   */
  shorthandPropertyIdentifierPattern(text?: string): Built<"shorthand_property_identifier_pattern">;
  /**
   * A `statement_identifier`, from its text.
   *
   * ```text
   * identifier
   * ```
   */
  statementIdentifier(text?: string): Built<"statement_identifier">;
  /**
   * A `string_fragment`, from its text.
   *
   * ```text
   * unescaped_double_jsx_string_fragment
   * ```
   */
  stringFragment(text?: string): Built<"string_fragment">;
  /** A `super`, from its text. */
  super(text?: string): Built<"super">;
  /** A `this`, from its text. */
  this(text?: string): Built<"this">;
  /** A `true`, from its text. */
  true(text?: string): Built<"true">;
  /** A `undefined`, from its text. */
  undefined(text?: string): Built<"undefined">;
}
