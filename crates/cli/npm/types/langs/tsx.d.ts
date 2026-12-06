// Auto-generated from tree-sitter-tsx
/* eslint-disable */
/* prettier-ignore */
type tsxTypes = {"declaration":{"type":"declaration","named":true,"subtypes":[{"type":"abstract_class_declaration","named":true},{"type":"ambient_declaration","named":true},{"type":"class_declaration","named":true},{"type":"enum_declaration","named":true},{"type":"function_declaration","named":true},{"type":"function_signature","named":true},{"type":"generator_function_declaration","named":true},{"type":"import_alias","named":true},{"type":"interface_declaration","named":true},{"type":"internal_module","named":true},{"type":"lexical_declaration","named":true},{"type":"module","named":true},{"type":"type_alias_declaration","named":true},{"type":"variable_declaration","named":true}]},"expression":{"type":"expression","named":true,"subtypes":[{"type":"as_expression","named":true},{"type":"assignment_expression","named":true},{"type":"augmented_assignment_expression","named":true},{"type":"await_expression","named":true},{"type":"binary_expression","named":true},{"type":"instantiation_expression","named":true},{"type":"internal_module","named":true},{"type":"jsx_element","named":true},{"type":"jsx_self_closing_element","named":true},{"type":"new_expression","named":true},{"type":"primary_expression","named":true},{"type":"satisfies_expression","named":true},{"type":"ternary_expression","named":true},{"type":"unary_expression","named":true},{"type":"update_expression","named":true},{"type":"yield_expression","named":true}]},"pattern":{"type":"pattern","named":true,"subtypes":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"non_null_expression","named":true},{"type":"object_pattern","named":true},{"type":"rest_pattern","named":true},{"type":"subscript_expression","named":true},{"type":"undefined","named":true}]},"primary_expression":{"type":"primary_expression","named":true,"subtypes":[{"type":"array","named":true},{"type":"arrow_function","named":true},{"type":"call_expression","named":true},{"type":"class","named":true},{"type":"false","named":true},{"type":"function_expression","named":true},{"type":"generator_function","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"meta_property","named":true},{"type":"non_null_expression","named":true},{"type":"null","named":true},{"type":"number","named":true},{"type":"object","named":true},{"type":"parenthesized_expression","named":true},{"type":"regex","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"super","named":true},{"type":"template_string","named":true},{"type":"this","named":true},{"type":"true","named":true},{"type":"undefined","named":true}]},"primary_type":{"type":"primary_type","named":true,"subtypes":[{"type":"array_type","named":true},{"type":"conditional_type","named":true},{"type":"existential_type","named":true},{"type":"flow_maybe_type","named":true},{"type":"generic_type","named":true},{"type":"index_type_query","named":true},{"type":"intersection_type","named":true},{"type":"literal_type","named":true},{"type":"lookup_type","named":true},{"type":"nested_type_identifier","named":true},{"type":"object_type","named":true},{"type":"parenthesized_type","named":true},{"type":"predefined_type","named":true},{"type":"template_literal_type","named":true},{"type":"this_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_query","named":true},{"type":"union_type","named":true}]},"statement":{"type":"statement","named":true,"subtypes":[{"type":"break_statement","named":true},{"type":"continue_statement","named":true},{"type":"debugger_statement","named":true},{"type":"declaration","named":true},{"type":"do_statement","named":true},{"type":"empty_statement","named":true},{"type":"export_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_in_statement","named":true},{"type":"for_statement","named":true},{"type":"if_statement","named":true},{"type":"import_statement","named":true},{"type":"labeled_statement","named":true},{"type":"return_statement","named":true},{"type":"statement_block","named":true},{"type":"switch_statement","named":true},{"type":"throw_statement","named":true},{"type":"try_statement","named":true},{"type":"while_statement","named":true},{"type":"with_statement","named":true}]},"type":{"type":"type","named":true,"subtypes":[{"type":"call_expression","named":true},{"type":"constructor_type","named":true},{"type":"function_type","named":true},{"type":"infer_type","named":true},{"type":"member_expression","named":true},{"type":"primary_type","named":true},{"type":"readonly_type","named":true}]},"abstract_class_declaration":{"type":"abstract_class_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"class_body","named":true}]},"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"class_heritage","named":true}]}},"abstract_method_signature":{"type":"abstract_method_signature","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"accessibility_modifier","named":true},{"type":"override_modifier","named":true}]}},"accessibility_modifier":{"type":"accessibility_modifier","named":true,"fields":{}},"adding_type_annotation":{"type":"adding_type_annotation","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"ambient_declaration":{"type":"ambient_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"declaration","named":true},{"type":"property_identifier","named":true},{"type":"statement_block","named":true},{"type":"type","named":true}]}},"arguments":{"type":"arguments","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"spread_element","named":true}]}},"array":{"type":"array","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"spread_element","named":true}]}},"array_pattern":{"type":"array_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"assignment_pattern","named":true},{"type":"pattern","named":true}]}},"array_type":{"type":"array_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"primary_type","named":true}]}},"arrow_function":{"type":"arrow_function","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"statement_block","named":true}]},"parameter":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":false,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"as_expression":{"type":"as_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"type","named":true}]}},"asserts":{"type":"asserts","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"this","named":true},{"type":"type_predicate","named":true}]}},"asserts_annotation":{"type":"asserts_annotation","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"asserts","named":true}]}},"assignment_expression":{"type":"assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"non_null_expression","named":true},{"type":"object_pattern","named":true},{"type":"parenthesized_expression","named":true},{"type":"subscript_expression","named":true},{"type":"undefined","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"assignment_pattern":{"type":"assignment_pattern","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"pattern","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"augmented_assignment_expression":{"type":"augmented_assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"non_null_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"subscript_expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"await_expression":{"type":"await_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"binary_expression":{"type":"binary_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"private_property_identifier","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"break_statement":{"type":"break_statement","named":true,"fields":{"label":{"multiple":false,"required":false,"types":[{"type":"statement_identifier","named":true}]}}},"call_expression":{"type":"call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"arguments","named":true},{"type":"template_string","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"import","named":true}]},"type_arguments":{"multiple":false,"required":false,"types":[{"type":"type_arguments","named":true}]}}},"call_signature":{"type":"call_signature","named":true,"fields":{"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"catch_clause":{"type":"catch_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"parameter":{"multiple":false,"required":false,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"object_pattern","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_annotation","named":true}]}}},"class":{"type":"class","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"class_body","named":true}]},"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"class_heritage","named":true}]}},"class_body":{"type":"class_body","named":true,"fields":{"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"abstract_method_signature","named":true},{"type":"class_static_block","named":true},{"type":"index_signature","named":true},{"type":"method_definition","named":true},{"type":"method_signature","named":true},{"type":"public_field_definition","named":true}]}},"class_declaration":{"type":"class_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"class_body","named":true}]},"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"class_heritage","named":true}]}},"class_heritage":{"type":"class_heritage","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"extends_clause","named":true},{"type":"implements_clause","named":true}]}},"class_static_block":{"type":"class_static_block","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]}}},"computed_property_name":{"type":"computed_property_name","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"conditional_type":{"type":"conditional_type","named":true,"fields":{"alternative":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"left":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"constraint":{"type":"constraint","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"construct_signature":{"type":"construct_signature","named":true,"fields":{"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"constructor_type":{"type":"constructor_type","named":true,"fields":{"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"continue_statement":{"type":"continue_statement","named":true,"fields":{"label":{"multiple":false,"required":false,"types":[{"type":"statement_identifier","named":true}]}}},"debugger_statement":{"type":"debugger_statement","named":true,"fields":{}},"decorator":{"type":"decorator","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"call_expression","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"parenthesized_expression","named":true}]}},"default_type":{"type":"default_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"do_statement":{"type":"do_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"else_clause":{"type":"else_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}},"empty_statement":{"type":"empty_statement","named":true,"fields":{}},"enum_assignment":{"type":"enum_assignment","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"enum_body":{"type":"enum_body","named":true,"fields":{"name":{"multiple":true,"required":false,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"enum_assignment","named":true}]}},"enum_declaration":{"type":"enum_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"enum_body","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}}},"existential_type":{"type":"existential_type","named":true,"fields":{}},"export_clause":{"type":"export_clause","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"export_specifier","named":true}]}},"export_specifier":{"type":"export_specifier","named":true,"fields":{"alias":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"string","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"string","named":true}]}}},"export_statement":{"type":"export_statement","named":true,"fields":{"declaration":{"multiple":false,"required":false,"types":[{"type":"declaration","named":true}]},"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"source":{"multiple":false,"required":false,"types":[{"type":"string","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"export_clause","named":true},{"type":"expression","named":true},{"type":"identifier","named":true},{"type":"namespace_export","named":true}]}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"extends_clause":{"type":"extends_clause","named":true,"fields":{"type_arguments":{"multiple":true,"required":false,"types":[{"type":"type_arguments","named":true}]},"value":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}}},"extends_type_clause":{"type":"extends_type_clause","named":true,"fields":{"type":{"multiple":true,"required":true,"types":[{"type":"generic_type","named":true},{"type":"nested_type_identifier","named":true},{"type":"type_identifier","named":true}]}}},"finally_clause":{"type":"finally_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]}}},"flow_maybe_type":{"type":"flow_maybe_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"primary_type","named":true}]}},"for_in_statement":{"type":"for_in_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"kind":{"multiple":false,"required":false,"types":[]},"left":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"non_null_expression","named":true},{"type":"object_pattern","named":true},{"type":"parenthesized_expression","named":true},{"type":"subscript_expression","named":true},{"type":"undefined","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"for_statement":{"type":"for_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":true,"required":true,"types":[{"type":"empty_statement","named":true},{"type":"expression","named":true},{"type":"sequence_expression","named":true}]},"increment":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]},"initializer":{"multiple":false,"required":true,"types":[{"type":"empty_statement","named":true},{"type":"expression","named":true},{"type":"lexical_declaration","named":true},{"type":"sequence_expression","named":true},{"type":"variable_declaration","named":true}]}}},"formal_parameters":{"type":"formal_parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"optional_parameter","named":true},{"type":"required_parameter","named":true}]}},"function_declaration":{"type":"function_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"function_expression":{"type":"function_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"function_signature":{"type":"function_signature","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"function_type":{"type":"function_type","named":true,"fields":{"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":true,"types":[{"type":"asserts","named":true},{"type":"type","named":true},{"type":"type_predicate","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"generator_function":{"type":"generator_function","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"generator_function_declaration":{"type":"generator_function_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"generic_type":{"type":"generic_type","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"nested_type_identifier","named":true},{"type":"type_identifier","named":true}]},"type_arguments":{"multiple":false,"required":true,"types":[{"type":"type_arguments","named":true}]}}},"identifier":{"type":"identifier","named":true,"fields":{}},"if_statement":{"type":"if_statement","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"else_clause","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}}},"implements_clause":{"type":"implements_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true}]}},"import":{"type":"import","named":true,"fields":{}},"import_alias":{"type":"import_alias","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"nested_identifier","named":true}]}},"import_attribute":{"type":"import_attribute","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"object","named":true}]}},"import_clause":{"type":"import_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"named_imports","named":true},{"type":"namespace_import","named":true}]}},"import_require_clause":{"type":"import_require_clause","named":true,"fields":{"source":{"multiple":false,"required":true,"types":[{"type":"string","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"import_specifier":{"type":"import_specifier","named":true,"fields":{"alias":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"string","named":true}]}}},"import_statement":{"type":"import_statement","named":true,"fields":{"source":{"multiple":false,"required":false,"types":[{"type":"string","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"import_attribute","named":true},{"type":"import_clause","named":true},{"type":"import_require_clause","named":true}]}},"index_signature":{"type":"index_signature","named":true,"fields":{"index_type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"sign":{"multiple":false,"required":false,"types":[]},"type":{"multiple":false,"required":true,"types":[{"type":"adding_type_annotation","named":true},{"type":"omitting_type_annotation","named":true},{"type":"opting_type_annotation","named":true},{"type":"type_annotation","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"mapped_type_clause","named":true}]}},"index_type_query":{"type":"index_type_query","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"primary_type","named":true}]}},"infer_type":{"type":"infer_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true},{"type":"type_identifier","named":true}]}},"instantiation_expression":{"type":"instantiation_expression","named":true,"fields":{"function":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"import","named":true},{"type":"member_expression","named":true},{"type":"subscript_expression","named":true}]},"type_arguments":{"multiple":false,"required":true,"types":[{"type":"type_arguments","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"interface_body":{"type":"interface_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"call_signature","named":true},{"type":"construct_signature","named":true},{"type":"export_statement","named":true},{"type":"index_signature","named":true},{"type":"method_signature","named":true},{"type":"property_signature","named":true}]}},"interface_declaration":{"type":"interface_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"interface_body","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"extends_type_clause","named":true}]}},"internal_module":{"type":"internal_module","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"nested_identifier","named":true},{"type":"string","named":true}]}}},"intersection_type":{"type":"intersection_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true}]}},"jsx_attribute":{"type":"jsx_attribute","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"jsx_element","named":true},{"type":"jsx_expression","named":true},{"type":"jsx_namespace_name","named":true},{"type":"jsx_self_closing_element","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]}},"jsx_closing_element":{"type":"jsx_closing_element","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"jsx_namespace_name","named":true},{"type":"member_expression","named":true}]}}},"jsx_element":{"type":"jsx_element","named":true,"fields":{"close_tag":{"multiple":false,"required":true,"types":[{"type":"jsx_closing_element","named":true}]},"open_tag":{"multiple":false,"required":true,"types":[{"type":"jsx_opening_element","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"html_character_reference","named":true},{"type":"jsx_element","named":true},{"type":"jsx_expression","named":true},{"type":"jsx_self_closing_element","named":true},{"type":"jsx_text","named":true}]}},"jsx_expression":{"type":"jsx_expression","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true},{"type":"spread_element","named":true}]}},"jsx_namespace_name":{"type":"jsx_namespace_name","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]}},"jsx_opening_element":{"type":"jsx_opening_element","named":true,"fields":{"attribute":{"multiple":true,"required":false,"types":[{"type":"jsx_attribute","named":true},{"type":"jsx_expression","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"jsx_namespace_name","named":true},{"type":"member_expression","named":true}]},"type_arguments":{"multiple":false,"required":false,"types":[{"type":"type_arguments","named":true}]}}},"jsx_self_closing_element":{"type":"jsx_self_closing_element","named":true,"fields":{"attribute":{"multiple":true,"required":false,"types":[{"type":"jsx_attribute","named":true},{"type":"jsx_expression","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"jsx_namespace_name","named":true},{"type":"member_expression","named":true}]},"type_arguments":{"multiple":false,"required":false,"types":[{"type":"type_arguments","named":true}]}}},"labeled_statement":{"type":"labeled_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"label":{"multiple":false,"required":true,"types":[{"type":"statement_identifier","named":true}]}}},"lexical_declaration":{"type":"lexical_declaration","named":true,"fields":{"kind":{"multiple":false,"required":true,"types":[]}},"children":{"multiple":true,"required":true,"types":[{"type":"variable_declarator","named":true}]}},"literal_type":{"type":"literal_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"false","named":true},{"type":"null","named":true},{"type":"number","named":true},{"type":"string","named":true},{"type":"true","named":true},{"type":"unary_expression","named":true},{"type":"undefined","named":true}]}},"lookup_type":{"type":"lookup_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true}]}},"mapped_type_clause":{"type":"mapped_type_clause","named":true,"fields":{"alias":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"member_expression":{"type":"member_expression","named":true,"fields":{"object":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"import","named":true}]},"optional_chain":{"multiple":false,"required":false,"types":[{"type":"optional_chain","named":true}]},"property":{"multiple":false,"required":true,"types":[{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true}]}}},"meta_property":{"type":"meta_property","named":true,"fields":{}},"method_definition":{"type":"method_definition","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"accessibility_modifier","named":true},{"type":"override_modifier","named":true}]}},"method_signature":{"type":"method_signature","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"asserts_annotation","named":true},{"type":"type_annotation","named":true},{"type":"type_predicate_annotation","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"accessibility_modifier","named":true},{"type":"override_modifier","named":true}]}},"module":{"type":"module","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"statement_block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"nested_identifier","named":true},{"type":"string","named":true}]}}},"named_imports":{"type":"named_imports","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"import_specifier","named":true}]}},"namespace_export":{"type":"namespace_export","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"string","named":true}]}},"namespace_import":{"type":"namespace_import","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"nested_identifier":{"type":"nested_identifier","named":true,"fields":{"object":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"member_expression","named":true}]},"property":{"multiple":false,"required":true,"types":[{"type":"property_identifier","named":true}]}}},"nested_type_identifier":{"type":"nested_type_identifier","named":true,"fields":{"module":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"nested_identifier","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]}}},"new_expression":{"type":"new_expression","named":true,"fields":{"arguments":{"multiple":false,"required":false,"types":[{"type":"arguments","named":true}]},"constructor":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]},"type_arguments":{"multiple":false,"required":false,"types":[{"type":"type_arguments","named":true}]}}},"non_null_expression":{"type":"non_null_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"object":{"type":"object","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"method_definition","named":true},{"type":"pair","named":true},{"type":"shorthand_property_identifier","named":true},{"type":"spread_element","named":true}]}},"object_assignment_pattern":{"type":"object_assignment_pattern","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"object_pattern","named":true},{"type":"shorthand_property_identifier_pattern","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"object_pattern":{"type":"object_pattern","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"object_assignment_pattern","named":true},{"type":"pair_pattern","named":true},{"type":"rest_pattern","named":true},{"type":"shorthand_property_identifier_pattern","named":true}]}},"object_type":{"type":"object_type","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"call_signature","named":true},{"type":"construct_signature","named":true},{"type":"export_statement","named":true},{"type":"index_signature","named":true},{"type":"method_signature","named":true},{"type":"property_signature","named":true}]}},"omitting_type_annotation":{"type":"omitting_type_annotation","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"opting_type_annotation":{"type":"opting_type_annotation","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"optional_chain":{"type":"optional_chain","named":true,"fields":{}},"optional_parameter":{"type":"optional_parameter","named":true,"fields":{"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"pattern":{"multiple":false,"required":false,"types":[{"type":"pattern","named":true},{"type":"this","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_annotation","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"accessibility_modifier","named":true},{"type":"override_modifier","named":true}]}},"optional_type":{"type":"optional_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"override_modifier":{"type":"override_modifier","named":true,"fields":{}},"pair":{"type":"pair","named":true,"fields":{"key":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"pair_pattern":{"type":"pair_pattern","named":true,"fields":{"key":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"assignment_pattern","named":true},{"type":"pattern","named":true}]}}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{"type":{"multiple":false,"required":false,"types":[{"type":"type_annotation","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"call_expression","named":true},{"type":"expression","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"sequence_expression","named":true}]}},"parenthesized_type":{"type":"parenthesized_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"predefined_type":{"type":"predefined_type","named":true,"fields":{}},"program":{"type":"program","named":true,"root":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"hash_bang_line","named":true},{"type":"statement","named":true}]}},"property_signature":{"type":"property_signature","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_annotation","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"accessibility_modifier","named":true},{"type":"override_modifier","named":true}]}},"public_field_definition":{"type":"public_field_definition","named":true,"fields":{"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"computed_property_name","named":true},{"type":"number","named":true},{"type":"private_property_identifier","named":true},{"type":"property_identifier","named":true},{"type":"string","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_annotation","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"accessibility_modifier","named":true},{"type":"override_modifier","named":true}]}},"readonly_type":{"type":"readonly_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"regex":{"type":"regex","named":true,"fields":{"flags":{"multiple":false,"required":false,"types":[{"type":"regex_flags","named":true}]},"pattern":{"multiple":false,"required":true,"types":[{"type":"regex_pattern","named":true}]}}},"required_parameter":{"type":"required_parameter","named":true,"fields":{"decorator":{"multiple":true,"required":false,"types":[{"type":"decorator","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"rest_pattern","named":true}]},"pattern":{"multiple":false,"required":false,"types":[{"type":"pattern","named":true},{"type":"this","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_annotation","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"accessibility_modifier","named":true},{"type":"override_modifier","named":true}]}},"rest_pattern":{"type":"rest_pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"member_expression","named":true},{"type":"non_null_expression","named":true},{"type":"object_pattern","named":true},{"type":"subscript_expression","named":true},{"type":"undefined","named":true}]}},"rest_type":{"type":"rest_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"return_statement":{"type":"return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"satisfies_expression":{"type":"satisfies_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"type","named":true}]}},"sequence_expression":{"type":"sequence_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"spread_element":{"type":"spread_element","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"statement_block":{"type":"statement_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}},"string":{"type":"string","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"html_character_reference","named":true},{"type":"string_fragment","named":true}]}},"subscript_expression":{"type":"subscript_expression","named":true,"fields":{"index":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"number","named":true},{"type":"predefined_type","named":true},{"type":"sequence_expression","named":true},{"type":"string","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"optional_chain":{"multiple":false,"required":false,"types":[{"type":"optional_chain","named":true}]}}},"switch_body":{"type":"switch_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"switch_case","named":true},{"type":"switch_default","named":true}]}},"switch_case":{"type":"switch_case","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}}},"switch_default":{"type":"switch_default","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}}},"switch_statement":{"type":"switch_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"switch_body","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"template_literal_type":{"type":"template_literal_type","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"string_fragment","named":true},{"type":"template_type","named":true}]}},"template_string":{"type":"template_string","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"string_fragment","named":true},{"type":"template_substitution","named":true}]}},"template_substitution":{"type":"template_substitution","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"template_type":{"type":"template_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"infer_type","named":true},{"type":"primary_type","named":true}]}},"ternary_expression":{"type":"ternary_expression","named":true,"fields":{"alternative":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"throw_statement":{"type":"throw_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"try_statement":{"type":"try_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement_block","named":true}]},"finalizer":{"multiple":false,"required":false,"types":[{"type":"finally_clause","named":true}]},"handler":{"multiple":false,"required":false,"types":[{"type":"catch_clause","named":true}]}}},"tuple_type":{"type":"tuple_type","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"optional_parameter","named":true},{"type":"optional_type","named":true},{"type":"required_parameter","named":true},{"type":"rest_type","named":true},{"type":"type","named":true}]}},"type_alias_declaration":{"type":"type_alias_declaration","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"type_annotation":{"type":"type_annotation","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}},"type_arguments":{"type":"type_arguments","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true}]}},"type_parameter":{"type":"type_parameter","named":true,"fields":{"constraint":{"multiple":false,"required":false,"types":[{"type":"constraint","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"default_type","named":true}]}}},"type_parameters":{"type":"type_parameters","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type_parameter","named":true}]}},"type_predicate":{"type":"type_predicate","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"this","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type","named":true}]}}},"type_predicate_annotation":{"type":"type_predicate_annotation","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type_predicate","named":true}]}},"type_query":{"type":"type_query","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"call_expression","named":true},{"type":"identifier","named":true},{"type":"instantiation_expression","named":true},{"type":"member_expression","named":true},{"type":"subscript_expression","named":true},{"type":"this","named":true}]}},"unary_expression":{"type":"unary_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"number","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"union_type":{"type":"union_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type","named":true}]}},"update_expression":{"type":"update_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"variable_declaration":{"type":"variable_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"variable_declarator","named":true}]}},"variable_declarator":{"type":"variable_declarator","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"array_pattern","named":true},{"type":"identifier","named":true},{"type":"object_pattern","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type_annotation","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"while_statement":{"type":"while_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"with_statement":{"type":"with_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"yield_expression":{"type":"yield_expression","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"comment":{"type":"comment","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"false":{"type":"false","named":true},"hash_bang_line":{"type":"hash_bang_line","named":true},"html_character_reference":{"type":"html_character_reference","named":true},"html_comment":{"type":"html_comment","named":true},"jsx_text":{"type":"jsx_text","named":true},"null":{"type":"null","named":true},"number":{"type":"number","named":true},"private_property_identifier":{"type":"private_property_identifier","named":true},"property_identifier":{"type":"property_identifier","named":true},"regex_flags":{"type":"regex_flags","named":true},"regex_pattern":{"type":"regex_pattern","named":true},"shorthand_property_identifier":{"type":"shorthand_property_identifier","named":true},"shorthand_property_identifier_pattern":{"type":"shorthand_property_identifier_pattern","named":true},"statement_identifier":{"type":"statement_identifier","named":true},"string_fragment":{"type":"string_fragment","named":true},"super":{"type":"super","named":true},"this":{"type":"this","named":true},"this_type":{"type":"this_type","named":true},"true":{"type":"true","named":true},"type_identifier":{"type":"type_identifier","named":true},"undefined":{"type":"undefined","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = tsxTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "accessibility_modifier"
  | "debugger_statement"
  | "empty_statement"
  | "existential_type"
  | "identifier"
  | "import"
  | "meta_property"
  | "optional_chain"
  | "override_modifier"
  | "predefined_type"
  | "comment"
  | "escape_sequence"
  | "false"
  | "hash_bang_line"
  | "html_character_reference"
  | "html_comment"
  | "jsx_text"
  | "null"
  | "number"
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
  | "this_type"
  | "true"
  | "type_identifier"
  | "undefined"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `declaration`: `abstract_class_declaration`, `ambient_declaration`, `class_declaration`, `enum_declaration`, `function_declaration`, `function_signature`, … */
  export type Declaration =
    | "abstract_class_declaration"
    | "ambient_declaration"
    | "class_declaration"
    | "enum_declaration"
    | "function_declaration"
    | "function_signature"
    | "generator_function_declaration"
    | "import_alias"
    | "interface_declaration"
    | "internal_module"
    | "lexical_declaration"
    | "module"
    | "type_alias_declaration"
    | "variable_declaration";
  /** `expression`: `as_expression`, `assignment_expression`, `augmented_assignment_expression`, `await_expression`, `binary_expression`, `instantiation_expression`, … */
  export type Expression =
    | "as_expression"
    | "assignment_expression"
    | "augmented_assignment_expression"
    | "await_expression"
    | "binary_expression"
    | "instantiation_expression"
    | "internal_module"
    | "jsx_element"
    | "jsx_self_closing_element"
    | "new_expression"
    | Kind.PrimaryExpression
    | "satisfies_expression"
    | "ternary_expression"
    | "unary_expression"
    | "update_expression"
    | "yield_expression";
  /** `pattern`: `array_pattern`, `identifier`, `member_expression`, `non_null_expression`, `object_pattern`, `rest_pattern`, … */
  export type Pattern =
    | "array_pattern"
    | "identifier"
    | "member_expression"
    | "non_null_expression"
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
    | "non_null_expression"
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
  /** `primary_type`: `array_type`, `conditional_type`, `existential_type`, `flow_maybe_type`, `generic_type`, `index_type_query`, … */
  export type PrimaryType =
    | "array_type"
    | "conditional_type"
    | "existential_type"
    | "flow_maybe_type"
    | "generic_type"
    | "index_type_query"
    | "intersection_type"
    | "literal_type"
    | "lookup_type"
    | "nested_type_identifier"
    | "object_type"
    | "parenthesized_type"
    | "predefined_type"
    | "template_literal_type"
    | "this_type"
    | "tuple_type"
    | "type_identifier"
    | "type_query"
    | "union_type";
  /** `statement`: `break_statement`, `continue_statement`, `debugger_statement`, `abstract_class_declaration`, `ambient_declaration`, `class_declaration`, … */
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
  /** `type`: `call_expression`, `constructor_type`, `function_type`, `infer_type`, `member_expression`, `array_type`, … */
  export type Type =
    | "call_expression"
    | "constructor_type"
    | "function_type"
    | "infer_type"
    | "member_expression"
    | Kind.PrimaryType
    | "readonly_type";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.abstractClassDeclaration()`: a `abstract_class_declaration`.
   *
   * ```text
   * [‹decorator›…] abstract class ‹name› [‹typeParameters›] [class_heritage] ‹body›
   * ```
   */
  export interface AbstractClassDeclaration {
    /** `class_body`. Leave it out for an empty `class_body`. */
    body?: Child<"class_body">;
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `class_heritage` */
    children?: Child<"class_heritage">[];
  }
  /**
   * The input of `b.abstractMethodSignature()`: a `abstract_method_signature`.
   *
   * ```text
   * [accessibility_modifier] abstract [override_modifier] [get | set | *] ‹name› [?] [‹typeParameters›] ‹parameters› [‹returnType›]
   * ```
   */
  export interface AbstractMethodSignature {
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
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `accessibility_modifier`, `override_modifier` */
    children?: (Child<"accessibility_modifier" | "override_modifier"> | Leaf | string)[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `?` keyword. */
    "?"?: boolean;
    /** Prints the `get` keyword. */
    get?: boolean;
    /** Prints the `set` keyword. */
    set?: boolean;
  }
  /**
   * The input of `b.addingTypeAnnotation()`: a `adding_type_annotation`.
   *
   * ```text
   * +?: type
   * ```
   */
  export interface AddingTypeAnnotation {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.ambientDeclaration()`: a `ambient_declaration`.
   *
   * ```text
   * declare (declaration | global statement_block | module . property_identifier : type ;)
   * ```
   */
  export interface AmbientDeclaration {
    /** The children, in order. Each is one of `declaration`, `property_identifier`, `statement_block`, `type` */
    children?: (
      | Child<Kind.Declaration | "property_identifier" | "statement_block" | Kind.Type>
      | Leaf
      | string
    )[];
  }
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
   * The input of `b.arrayType()`: a `array_type`.
   *
   * ```text
   * primary_type [ ]
   * ```
   */
  export interface ArrayType {
    /** The children, in order. Each is `primary_type` */
    children: (Child<Kind.PrimaryType> | Leaf | string)[];
  }
  /**
   * The input of `b.arrowFunction()`: a `arrow_function`.
   *
   * ```text
   * [async] (‹parameter› | [‹typeParameters›] ‹parameters› [‹returnType›]) => ‹body›
   * ```
   */
  export interface ArrowFunction {
    /** One of `expression`, `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<Kind.Expression | "statement_block"> | Leaf | string;
    /** `identifier` */
    parameter?: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.asExpression()`: a `as_expression`.
   *
   * ```text
   * expression as (const | type)
   * ```
   */
  export interface AsExpression {
    /** The children, in order. Each is one of `expression`, `type` */
    children: (Child<Kind.Expression | Kind.Type> | Leaf | string)[];
    /** Prints the `const` keyword. */
    const?: boolean;
  }
  /**
   * The input of `b.asserts()`: a `asserts`.
   *
   * ```text
   * asserts (type_predicate | identifier | this)
   * ```
   */
  export interface Asserts {
    /** The children, in order. Each is one of `identifier`, `this`, `type_predicate` */
    children: (Child<"identifier" | "this" | "type_predicate"> | Leaf | string)[];
  }
  /**
   * The input of `b.assertsAnnotation()`: a `asserts_annotation`.
   *
   * ```text
   * : asserts
   * ```
   */
  export interface AssertsAnnotation {
    /** The children, in order. Each is `asserts` */
    children: Child<"asserts">[];
  }
  /**
   * The input of `b.assignmentExpression()`: a `assignment_expression`.
   *
   * ```text
   * [using] ‹left› = ‹right›
   * ```
   */
  export interface AssignmentExpression {
    /** One of `array_pattern`, `identifier`, `member_expression`, `non_null_expression`, `object_pattern`, `parenthesized_expression`, …. Leave it out for an empty `array_pattern`. */
    left?:
      | Child<
          | "array_pattern"
          | "identifier"
          | "member_expression"
          | "non_null_expression"
          | "object_pattern"
          | "parenthesized_expression"
          | "call_expression"
          | Kind.Expression
          | "sequence_expression"
          | "type_annotation"
          | "subscript_expression"
          | "undefined"
        >
      | Leaf
      | string;
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
    /** Prints the `using` keyword. */
    using?: boolean;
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
    /** One of `identifier`, `member_expression`, `non_null_expression`, `parenthesized_expression`, `call_expression`, `expression`, … */
    left:
      | Child<
          | "identifier"
          | "member_expression"
          | "non_null_expression"
          | "parenthesized_expression"
          | "call_expression"
          | Kind.Expression
          | "sequence_expression"
          | "type_annotation"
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
   * (‹function› [‹typeArguments›] ‹arguments› | ‹function› ‹arguments› | ‹function› ?. [‹typeArguments›] ‹arguments›)
   * ```
   */
  export interface CallExpression {
    /** One of `arguments`, `template_string`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments" | "template_string">;
    /** One of `expression`, `import` */
    function: Child<Kind.Expression | "import"> | Leaf | string;
    /** `type_arguments` */
    typeArguments?: Child<"type_arguments">;
  }
  /**
   * The input of `b.callSignature()`: a `call_signature`.
   *
   * ```text
   * [‹typeParameters›] ‹parameters› [‹returnType›]
   * ```
   */
  export interface CallSignature {
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
  }
  /**
   * The input of `b.catchClause()`: a `catch_clause`.
   *
   * ```text
   * catch [ ‹parameter› [‹type›] ] ‹body›
   * ```
   */
  export interface CatchClause {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** One of `array_pattern`, `identifier`, `object_pattern`. Leave it out for an empty `array_pattern`. */
    parameter?: Child<"array_pattern" | "identifier" | "object_pattern"> | Leaf | string;
    /** `type_annotation` */
    type?: Child<"type_annotation">;
  }
  /**
   * The input of `b.class()`: a `class`.
   *
   * ```text
   * [‹decorator›…] class [‹name›] [‹typeParameters›] [class_heritage] ‹body›
   * ```
   */
  export interface Class {
    /** `class_body`. Leave it out for an empty `class_body`. */
    body?: Child<"class_body">;
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** `type_identifier` */
    name?: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `class_heritage` */
    children?: Child<"class_heritage">[];
  }
  /**
   * The input of `b.classBody()`: a `class_body`.
   *
   * ```text
   * { [([‹decorator›…] method_definition [;] | method_signature , | class_static_block | (abstract_method_signature | index_signature | method_…
   * ```
   */
  export interface ClassBody {
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** The children, in order. Each is one of `abstract_method_signature`, `class_static_block`, `index_signature`, `method_definition`, `method_signature`, `public_field_definition` */
    children?: Child<
      | "abstract_method_signature"
      | "class_static_block"
      | "index_signature"
      | "method_definition"
      | "method_signature"
      | "public_field_definition"
    >[];
  }
  /**
   * The input of `b.classDeclaration()`: a `class_declaration`.
   *
   * ```text
   * [‹decorator›…] class ‹name› [‹typeParameters›] [class_heritage] ‹body›
   * ```
   */
  export interface ClassDeclaration {
    /** `class_body`. Leave it out for an empty `class_body`. */
    body?: Child<"class_body">;
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `class_heritage` */
    children?: Child<"class_heritage">[];
  }
  /**
   * The input of `b.classHeritage()`: a `class_heritage`.
   *
   * ```text
   * (extends_clause [implements_clause] | implements_clause)
   * ```
   */
  export interface ClassHeritage {
    /** The children, in order. Each is one of `extends_clause`, `implements_clause` */
    children: Child<"extends_clause" | "implements_clause">[];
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
   * The input of `b.conditionalType()`: a `conditional_type`.
   *
   * ```text
   * ‹left› extends ‹right› ? ‹consequence› : ‹alternative›
   * ```
   */
  export interface ConditionalType {
    /** `type` */
    alternative: Child<Kind.Type> | Leaf | string;
    /** `type` */
    consequence: Child<Kind.Type> | Leaf | string;
    /** `type` */
    left: Child<Kind.Type> | Leaf | string;
    /** `type` */
    right: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.constraint()`: a `constraint`.
   *
   * ```text
   * (extends | :) type
   * ```
   */
  export interface Constraint {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
    /** Prints the `extends` keyword. */
    extends?: boolean;
  }
  /**
   * The input of `b.constructSignature()`: a `construct_signature`.
   *
   * ```text
   * [abstract] new [‹typeParameters›] ‹parameters› [‹type›]
   * ```
   */
  export interface ConstructSignature {
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** `type_annotation` */
    type?: Child<"type_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** Prints the `abstract` keyword. */
    abstract?: boolean;
  }
  /**
   * The input of `b.constructorType()`: a `constructor_type`.
   *
   * ```text
   * [abstract] new [‹typeParameters›] ‹parameters› => ‹type›
   * ```
   */
  export interface ConstructorType {
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** Prints the `abstract` keyword. */
    abstract?: boolean;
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
   * @ (identifier | member_expression | call_expression | parenthesized_expression)
   * ```
   */
  export interface Decorator {
    /** The children, in order. Each is one of `call_expression`, `identifier`, `member_expression`, `parenthesized_expression`, `expression`, `sequence_expression`, … */
    children: (
      | Child<
          | "call_expression"
          | "identifier"
          | "member_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "sequence_expression"
          | "type_annotation"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.defaultType()`: a `default_type`.
   *
   * ```text
   * = type
   * ```
   */
  export interface DefaultType {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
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
    /** One of `parenthesized_expression`, `call_expression`, `expression`, `identifier`, `member_expression`, `sequence_expression`, … */
    condition:
      | Child<
          | "parenthesized_expression"
          | "call_expression"
          | Kind.Expression
          | "identifier"
          | "member_expression"
          | "sequence_expression"
          | "type_annotation"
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
   * The input of `b.enumAssignment()`: a `enum_assignment`.
   *
   * ```text
   * ‹name› = ‹value›
   * ```
   */
  export interface EnumAssignment {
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
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.enumBody()`: a `enum_body`.
   *
   * ```text
   * { [(‹name› | enum_assignment) [, (‹name› | enum_assignment)…] [,]] }
   * ```
   */
  export interface EnumBody {
    /** One of `computed_property_name`, `number`, `private_property_identifier`, `property_identifier`, `string` */
    name?: Many<
      | Child<
          | "computed_property_name"
          | "number"
          | "private_property_identifier"
          | "property_identifier"
          | "string"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is `enum_assignment` */
    children?: Child<"enum_assignment">[];
  }
  /**
   * The input of `b.enumDeclaration()`: a `enum_declaration`.
   *
   * ```text
   * [const] enum ‹name› ‹body›
   * ```
   */
  export interface EnumDeclaration {
    /** `enum_body`. Leave it out for an empty `enum_body`. */
    body?: Child<"enum_body">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** Prints the `const` keyword. */
    const?: boolean;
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
   * [type | typeof] ‹name› [as ‹alias›]
   * ```
   */
  export interface ExportSpecifier {
    /** One of `identifier`, `string` */
    alias?: Child<"identifier" | "string"> | Leaf | string;
    /** One of `identifier`, `string` */
    name: Child<"identifier" | "string"> | Leaf | string;
    /** Prints the `type` keyword. */
    type?: boolean;
    /** Prints the `typeof` keyword. */
    typeof?: boolean;
  }
  /**
   * The input of `b.exportStatement()`: a `export_statement`.
   *
   * ```text
   * ((export (* from ‹source› | namespace_export from ‹source› | export_clause from ‹source› | export_clause) ; | [‹decorator›…] export (‹decla…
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
    /** The children, in order. Each is one of `export_clause`, `expression`, `identifier`, `namespace_export` */
    children?: (
      | Child<"export_clause" | Kind.Expression | "identifier" | "namespace_export">
      | Leaf
      | string
    )[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
    /** Prints the `export` keyword. */
    export?: boolean;
    /** Prints the `from` keyword. */
    from?: boolean;
    /** Prints the `type` keyword. */
    type?: boolean;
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
   * The input of `b.extendsClause()`: a `extends_clause`.
   *
   * ```text
   * extends ‹value› [‹typeArguments›] [, ‹value› [‹typeArguments›]…]
   * ```
   */
  export interface ExtendsClause {
    /** `type_arguments` */
    typeArguments?: Many<Child<"type_arguments">>;
    /** `expression` */
    value: Many<Child<Kind.Expression> | Leaf | string>;
  }
  /**
   * The input of `b.extendsTypeClause()`: a `extends_type_clause`.
   *
   * ```text
   * extends ‹type› [, ‹type›…]
   * ```
   */
  export interface ExtendsTypeClause {
    /** One of `generic_type`, `nested_type_identifier`, `type_identifier` */
    type: Many<
      Child<"generic_type" | "nested_type_identifier" | "type_identifier"> | Leaf | string
    >;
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
   * The input of `b.flowMaybeType()`: a `flow_maybe_type`.
   *
   * ```text
   * ? primary_type
   * ```
   */
  export interface FlowMaybeType {
    /** The children, in order. Each is `primary_type` */
    children: (Child<Kind.PrimaryType> | Leaf | string)[];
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
    /** `const`, `let`, `var` */
    kind?: "const" | "let" | "var";
    /** One of `array_pattern`, `identifier`, `member_expression`, `non_null_expression`, `object_pattern`, `parenthesized_expression`, …. Leave it out for an empty `array_pattern`. */
    left?:
      | Child<
          | "array_pattern"
          | "identifier"
          | "member_expression"
          | "non_null_expression"
          | "object_pattern"
          | "parenthesized_expression"
          | "call_expression"
          | Kind.Expression
          | "sequence_expression"
          | "type_annotation"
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
   * ( [(required_parameter | optional_parameter) [, (required_parameter | optional_parameter)…] [,]] )
   * ```
   */
  export interface FormalParameters {
    /** The children, in order. Each is one of `optional_parameter`, `required_parameter` */
    children?: Child<"optional_parameter" | "required_parameter">[];
  }
  /**
   * The input of `b.functionDeclaration()`: a `function_declaration`.
   *
   * ```text
   * [async] function ‹name› [‹typeParameters›] ‹parameters› [‹returnType›] ‹body›
   * ```
   */
  export interface FunctionDeclaration {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.functionExpression()`: a `function_expression`.
   *
   * ```text
   * [async] function [‹name›] [‹typeParameters›] ‹parameters› [‹returnType›] ‹body›
   * ```
   */
  export interface FunctionExpression {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.functionSignature()`: a `function_signature`.
   *
   * ```text
   * [async] function ‹name› [‹typeParameters›] ‹parameters› [‹returnType›] ;
   * ```
   */
  export interface FunctionSignature {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.functionType()`: a `function_type`.
   *
   * ```text
   * [‹typeParameters›] ‹parameters› => ‹returnType›
   * ```
   */
  export interface FunctionType {
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `asserts`, `type`, `type_predicate` */
    returnType: Child<"asserts" | Kind.Type | "type_predicate"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
  }
  /**
   * The input of `b.generatorFunction()`: a `generator_function`.
   *
   * ```text
   * [async] function * [‹name›] [‹typeParameters›] ‹parameters› [‹returnType›] ‹body›
   * ```
   */
  export interface GeneratorFunction {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.generatorFunctionDeclaration()`: a `generator_function_declaration`.
   *
   * ```text
   * [async] function * ‹name› [‹typeParameters›] ‹parameters› [‹returnType›] ‹body›
   * ```
   */
  export interface GeneratorFunctionDeclaration {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** Prints the `async` keyword. */
    async?: boolean;
  }
  /**
   * The input of `b.genericType()`: a `generic_type`.
   *
   * ```text
   * ‹name› ‹typeArguments›
   * ```
   */
  export interface GenericType {
    /** One of `nested_type_identifier`, `type_identifier` */
    name: Child<"nested_type_identifier" | "type_identifier"> | Leaf | string;
    /** `type_arguments` */
    typeArguments: Child<"type_arguments">;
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
    /** One of `parenthesized_expression`, `call_expression`, `expression`, `identifier`, `member_expression`, `sequence_expression`, … */
    condition:
      | Child<
          | "parenthesized_expression"
          | "call_expression"
          | Kind.Expression
          | "identifier"
          | "member_expression"
          | "sequence_expression"
          | "type_annotation"
        >
      | Leaf
      | string;
    /** `statement` */
    consequence: Child<Kind.Statement> | Leaf | string;
  }
  /**
   * The input of `b.implementsClause()`: a `implements_clause`.
   *
   * ```text
   * implements type [, type…]
   * ```
   */
  export interface ImplementsClause {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.importAlias()`: a `import_alias`.
   *
   * ```text
   * import identifier = (identifier | nested_identifier) ;
   * ```
   */
  export interface ImportAlias {
    /** The children, in order. Each is one of `identifier`, `nested_identifier` */
    children: (Child<"identifier" | "nested_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.importAttribute()`: a `import_attribute`.
   *
   * ```text
   * (with | assert) object
   * ```
   */
  export interface ImportAttribute {
    /** The children, in order. Each is `object` */
    children?: Child<"object">[];
    /** Prints the `assert` keyword. */
    assert?: boolean;
    /** Prints the `with` keyword. */
    with?: boolean;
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
   * The input of `b.importRequireClause()`: a `import_require_clause`.
   *
   * ```text
   * identifier = require ( ‹source› )
   * ```
   */
  export interface ImportRequireClause {
    /** `string` */
    source: Child<"string">;
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.importSpecifier()`: a `import_specifier`.
   *
   * ```text
   * [type | typeof] (‹name› | ‹name› as ‹alias›)
   * ```
   */
  export interface ImportSpecifier {
    /** `identifier` */
    alias?: Child<"identifier"> | Leaf | string;
    /** One of `identifier`, `string` */
    name: Child<"identifier" | "string"> | Leaf | string;
    /** Prints the `type` keyword. */
    type?: boolean;
    /** Prints the `typeof` keyword. */
    typeof?: boolean;
  }
  /**
   * The input of `b.importStatement()`: a `import_statement`.
   *
   * ```text
   * import [type | typeof] (import_clause from ‹source› | import_require_clause | ‹source›) [import_attribute] ;
   * ```
   */
  export interface ImportStatement {
    /** `string` */
    source?: Child<"string">;
    /** The children, in order. Each is one of `import_attribute`, `import_clause`, `import_require_clause` */
    children?: Child<"import_attribute" | "import_clause" | "import_require_clause">[];
    /** Prints the `type` keyword. */
    type?: boolean;
    /** Prints the `typeof` keyword. */
    typeof?: boolean;
  }
  /**
   * The input of `b.indexSignature()`: a `index_signature`.
   *
   * ```text
   * [[‹sign›] readonly] [ (‹name› : ‹indexType› | mapped_type_clause) ] ‹type›
   * ```
   */
  export interface IndexSignature {
    /** `type` */
    indexType?: Child<Kind.Type> | Leaf | string;
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `+`, `-` */
    sign?: "+" | "-";
    /** One of `adding_type_annotation`, `omitting_type_annotation`, `opting_type_annotation`, `type_annotation` */
    type: Child<
      | "adding_type_annotation"
      | "omitting_type_annotation"
      | "opting_type_annotation"
      | "type_annotation"
    >;
    /** The children, in order. Each is `mapped_type_clause` */
    children?: Child<"mapped_type_clause">[];
  }
  /**
   * The input of `b.indexTypeQuery()`: a `index_type_query`.
   *
   * ```text
   * keyof primary_type
   * ```
   */
  export interface IndexTypeQuery {
    /** The children, in order. Each is `primary_type` */
    children: (Child<Kind.PrimaryType> | Leaf | string)[];
  }
  /**
   * The input of `b.inferType()`: a `infer_type`.
   *
   * ```text
   * infer type_identifier [extends type]
   * ```
   */
  export interface InferType {
    /** The children, in order. Each is one of `type`, `type_identifier` */
    children: (Child<Kind.Type | "type_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.instantiationExpression()`: a `instantiation_expression`.
   *
   * ```text
   * expression ‹typeArguments›
   * ```
   */
  export interface InstantiationExpression {
    /** One of `identifier`, `import`, `member_expression`, `subscript_expression` */
    function?:
      | Child<"identifier" | "import" | "member_expression" | "subscript_expression">
      | Leaf
      | string;
    /** `type_arguments` */
    typeArguments: Child<"type_arguments">;
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.interfaceBody()`: a `interface_body`.
   *
   * ```text
   * object_type
   * ```
   */
  export interface InterfaceBody {
    /** The children, in order. Each is one of `call_signature`, `construct_signature`, `export_statement`, `index_signature`, `method_signature`, `property_signature` */
    children?: Child<
      | "call_signature"
      | "construct_signature"
      | "export_statement"
      | "index_signature"
      | "method_signature"
      | "property_signature"
    >[];
  }
  /**
   * The input of `b.interfaceDeclaration()`: a `interface_declaration`.
   *
   * ```text
   * interface ‹name› [‹typeParameters›] [extends_type_clause] ‹body›
   * ```
   */
  export interface InterfaceDeclaration {
    /** `interface_body` */
    body: Child<"interface_body">;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `extends_type_clause` */
    children?: Child<"extends_type_clause">[];
  }
  /**
   * The input of `b.internalModule()`: a `internal_module`.
   *
   * ```text
   * namespace ‹name› [‹body›]
   * ```
   */
  export interface InternalModule {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** One of `identifier`, `nested_identifier`, `string` */
    name: Child<"identifier" | "nested_identifier" | "string"> | Leaf | string;
  }
  /**
   * The input of `b.intersectionType()`: a `intersection_type`.
   *
   * ```text
   * [type] & type
   * ```
   */
  export interface IntersectionType {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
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
    /** `jsx_opening_element` */
    openTag: Child<"jsx_opening_element">;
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
   * < [(‹name› | ‹name› [‹typeArguments›]) [‹attribute›…]] >
   * ```
   */
  export interface JsxOpeningElement {
    /** One of `jsx_attribute`, `jsx_expression`. Leave it out for an empty `jsx_expression`. */
    attribute?: Many<Child<"jsx_attribute" | "jsx_expression">>;
    /** One of `identifier`, `jsx_namespace_name`, `member_expression` */
    name?: Child<"identifier" | "jsx_namespace_name" | "member_expression"> | Leaf | string;
    /** `type_arguments` */
    typeArguments?: Child<"type_arguments">;
  }
  /**
   * The input of `b.jsxSelfClosingElement()`: a `jsx_self_closing_element`.
   *
   * ```text
   * < [(‹name› | ‹name› [‹typeArguments›]) [‹attribute›…]] />
   * ```
   */
  export interface JsxSelfClosingElement {
    /** One of `jsx_attribute`, `jsx_expression`. Leave it out for an empty `jsx_expression`. */
    attribute?: Many<Child<"jsx_attribute" | "jsx_expression">>;
    /** One of `identifier`, `jsx_namespace_name`, `member_expression` */
    name?: Child<"identifier" | "jsx_namespace_name" | "member_expression"> | Leaf | string;
    /** `type_arguments` */
    typeArguments?: Child<"type_arguments">;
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
   * The input of `b.literalType()`: a `literal_type`.
   *
   * ```text
   * (unary_expression | number | string | true | false | null | undefined)
   * ```
   */
  export interface LiteralType {
    /** The children, in order. Each is one of `false`, `null`, `number`, `string`, `true`, `unary_expression`, … */
    children: (
      | Child<"false" | "null" | "number" | "string" | "true" | "unary_expression" | "undefined">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.lookupType()`: a `lookup_type`.
   *
   * ```text
   * primary_type [ type ]
   * ```
   */
  export interface LookupType {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.mappedTypeClause()`: a `mapped_type_clause`.
   *
   * ```text
   * ‹name› in ‹type› [as ‹alias›]
   * ```
   */
  export interface MappedTypeClause {
    /** `type` */
    alias?: Child<Kind.Type> | Leaf | string;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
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
   * [accessibility_modifier] [static] [override_modifier] [readonly] [async] [get | set | *] ‹name› [?] [‹typeParameters›] ‹parameters› [‹retur…
   * ```
   */
  export interface MethodDefinition {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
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
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `accessibility_modifier`, `override_modifier` */
    children?: (Child<"accessibility_modifier" | "override_modifier"> | Leaf | string)[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `?` keyword. */
    "?"?: boolean;
    /** Prints the `async` keyword. */
    async?: boolean;
    /** Prints the `get` keyword. */
    get?: boolean;
    /** Prints the `readonly` keyword. */
    readonly?: boolean;
    /** Prints the `set` keyword. */
    set?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
  }
  /**
   * The input of `b.methodSignature()`: a `method_signature`.
   *
   * ```text
   * [accessibility_modifier] [static] [override_modifier] [readonly] [async] [get | set | *] ‹name› [?] [‹typeParameters›] ‹parameters› [‹retur…
   * ```
   */
  export interface MethodSignature {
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
    /** One of `asserts_annotation`, `type_annotation`, `type_predicate_annotation` */
    returnType?: Child<"asserts_annotation" | "type_annotation" | "type_predicate_annotation">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `accessibility_modifier`, `override_modifier` */
    children?: (Child<"accessibility_modifier" | "override_modifier"> | Leaf | string)[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `?` keyword. */
    "?"?: boolean;
    /** Prints the `async` keyword. */
    async?: boolean;
    /** Prints the `get` keyword. */
    get?: boolean;
    /** Prints the `readonly` keyword. */
    readonly?: boolean;
    /** Prints the `set` keyword. */
    set?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
  }
  /**
   * The input of `b.module()`: a `module`.
   *
   * ```text
   * module ‹name› [‹body›]
   * ```
   */
  export interface Module {
    /** `statement_block`. Leave it out for an empty `statement_block`. */
    body?: Child<"statement_block">;
    /** One of `identifier`, `nested_identifier`, `string` */
    name: Child<"identifier" | "nested_identifier" | "string"> | Leaf | string;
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
   * * as (identifier | string)
   * ```
   */
  export interface NamespaceExport {
    /** The children, in order. Each is one of `identifier`, `string` */
    children: (Child<"identifier" | "string"> | Leaf | string)[];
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
   * The input of `b.nestedIdentifier()`: a `nested_identifier`.
   *
   * ```text
   * ‹object› . ‹property›
   * ```
   */
  export interface NestedIdentifier {
    /** One of `identifier`, `member_expression` */
    object: Child<"identifier" | "member_expression"> | Leaf | string;
    /** `property_identifier` */
    property: Child<"property_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.nestedTypeIdentifier()`: a `nested_type_identifier`.
   *
   * ```text
   * ‹module› . ‹name›
   * ```
   */
  export interface NestedTypeIdentifier {
    /** One of `identifier`, `nested_identifier` */
    module: Child<"identifier" | "nested_identifier"> | Leaf | string;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.newExpression()`: a `new_expression`.
   *
   * ```text
   * new ‹constructor› [‹typeArguments›] [‹arguments›]
   * ```
   */
  export interface NewExpression {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments">;
    /** `primary_expression` */
    constructor: Child<Kind.PrimaryExpression> | Leaf | string;
    /** `type_arguments` */
    typeArguments?: Child<"type_arguments">;
  }
  /**
   * The input of `b.nonNullExpression()`: a `non_null_expression`.
   *
   * ```text
   * expression !
   * ```
   */
  export interface NonNullExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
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
   * The input of `b.objectType()`: a `object_type`.
   *
   * ```text
   * ({ | {|) [[, | ;] (export_statement | property_signature | call_signature | construct_signature | index_signature | method_signature) [(, |…
   * ```
   */
  export interface ObjectType {
    /** The children, in order. Each is one of `call_signature`, `construct_signature`, `export_statement`, `index_signature`, `method_signature`, `property_signature` */
    children?: Child<
      | "call_signature"
      | "construct_signature"
      | "export_statement"
      | "index_signature"
      | "method_signature"
      | "property_signature"
    >[];
  }
  /**
   * The input of `b.omittingTypeAnnotation()`: a `omitting_type_annotation`.
   *
   * ```text
   * -?: type
   * ```
   */
  export interface OmittingTypeAnnotation {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.optingTypeAnnotation()`: a `opting_type_annotation`.
   *
   * ```text
   * ?: type
   * ```
   */
  export interface OptingTypeAnnotation {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.optionalParameter()`: a `optional_parameter`.
   *
   * ```text
   * [‹decorator›…] [accessibility_modifier] [override_modifier] [readonly] ‹pattern› ? [‹type›] [= ‹value›]
   * ```
   */
  export interface OptionalParameter {
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** One of `pattern`, `this` */
    pattern?: Child<Kind.Pattern | "this"> | Leaf | string;
    /** `type_annotation` */
    type?: Child<"type_annotation">;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `accessibility_modifier`, `override_modifier` */
    children?: (Child<"accessibility_modifier" | "override_modifier"> | Leaf | string)[];
    /** Prints the `readonly` keyword. */
    readonly?: boolean;
  }
  /**
   * The input of `b.optionalType()`: a `optional_type`.
   *
   * ```text
   * type ?
   * ```
   */
  export interface OptionalType {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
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
   * ( (expression [‹type›] | sequence_expression) )
   * ```
   */
  export interface ParenthesizedExpression {
    /** `type_annotation` */
    type?: Child<"type_annotation">;
    /** The children, in order. Each is one of `call_expression`, `expression`, `identifier`, `member_expression`, `sequence_expression` */
    children: (
      | Child<
          | "call_expression"
          | Kind.Expression
          | "identifier"
          | "member_expression"
          | "sequence_expression"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.parenthesizedType()`: a `parenthesized_type`.
   *
   * ```text
   * ( type )
   * ```
   */
  export interface ParenthesizedType {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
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
   * The input of `b.propertySignature()`: a `property_signature`.
   *
   * ```text
   * [accessibility_modifier] [static] [override_modifier] [readonly] ‹name› [?] [‹type›]
   * ```
   */
  export interface PropertySignature {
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
    /** `type_annotation` */
    type?: Child<"type_annotation">;
    /** The children, in order. Each is one of `accessibility_modifier`, `override_modifier` */
    children?: (Child<"accessibility_modifier" | "override_modifier"> | Leaf | string)[];
    /** Prints the `?` keyword. */
    "?"?: boolean;
    /** Prints the `readonly` keyword. */
    readonly?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
  }
  /**
   * The input of `b.publicFieldDefinition()`: a `public_field_definition`.
   *
   * ```text
   * [‹decorator›…] [declare [accessibility_modifier] | accessibility_modifier [declare]] ([static] [override_modifier] [readonly] | [abstract] …
   * ```
   */
  export interface PublicFieldDefinition {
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
    /** `type_annotation` */
    type?: Child<"type_annotation">;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `accessibility_modifier`, `override_modifier` */
    children?: (Child<"accessibility_modifier" | "override_modifier"> | Leaf | string)[];
    /** Prints the `!` keyword. */
    "!"?: boolean;
    /** Prints the `?` keyword. */
    "?"?: boolean;
    /** Prints the `abstract readonly` keyword. */
    "abstract readonly"?: boolean;
    /** Prints the `accessor` keyword. */
    accessor?: boolean;
    /** Prints the `declare` keyword. */
    declare?: boolean;
    /** Prints the `readonly` keyword. */
    readonly?: boolean;
    /** Prints the `readonly abstract` keyword. */
    "readonly abstract"?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
  }
  /**
   * The input of `b.readonlyType()`: a `readonly_type`.
   *
   * ```text
   * readonly type
   * ```
   */
  export interface ReadonlyType {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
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
   * The input of `b.requiredParameter()`: a `required_parameter`.
   *
   * ```text
   * [‹decorator›…] [accessibility_modifier] [override_modifier] [readonly] ‹pattern› [‹type›] [= ‹value›]
   * ```
   */
  export interface RequiredParameter {
    /** `decorator` */
    decorator?: Many<Child<"decorator">>;
    /** One of `identifier`, `rest_pattern` */
    name?: Child<"identifier" | "rest_pattern"> | Leaf | string;
    /** One of `pattern`, `this` */
    pattern?: Child<Kind.Pattern | "this"> | Leaf | string;
    /** `type_annotation` */
    type?: Child<"type_annotation">;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `accessibility_modifier`, `override_modifier` */
    children?: (Child<"accessibility_modifier" | "override_modifier"> | Leaf | string)[];
    /** Prints the `readonly` keyword. */
    readonly?: boolean;
  }
  /**
   * The input of `b.restPattern()`: a `rest_pattern`.
   *
   * ```text
   * ... ((member_expression | subscript_expression | (undefined | identifier) | identifier | (object_pattern | array_pattern)) | non_null_expre…
   * ```
   */
  export interface RestPattern {
    /** The children, in order. Each is one of `array_pattern`, `identifier`, `member_expression`, `non_null_expression`, `object_pattern`, `subscript_expression`, … */
    children?: (
      | Child<
          | "array_pattern"
          | "identifier"
          | "member_expression"
          | "non_null_expression"
          | "object_pattern"
          | "subscript_expression"
          | "undefined"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.restType()`: a `rest_type`.
   *
   * ```text
   * ... type
   * ```
   */
  export interface RestType {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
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
   * The input of `b.satisfiesExpression()`: a `satisfies_expression`.
   *
   * ```text
   * expression satisfies type
   * ```
   */
  export interface SatisfiesExpression {
    /** The children, in order. Each is one of `expression`, `type` */
    children: (Child<Kind.Expression | Kind.Type> | Leaf | string)[];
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
    /** One of `expression`, `number`, `predefined_type`, `sequence_expression`, `string` */
    index:
      | Child<Kind.Expression | "number" | "predefined_type" | "sequence_expression" | "string">
      | Leaf
      | string;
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
    /** One of `parenthesized_expression`, `call_expression`, `expression`, `identifier`, `member_expression`, `sequence_expression`, … */
    value:
      | Child<
          | "parenthesized_expression"
          | "call_expression"
          | Kind.Expression
          | "identifier"
          | "member_expression"
          | "sequence_expression"
          | "type_annotation"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.templateLiteralType()`: a `template_literal_type`.
   *
   * ```text
   * ` [(string_fragment | template_type)…] `
   * ```
   */
  export interface TemplateLiteralType {
    /** The children, in order. Each is one of `string_fragment`, `template_type` */
    children?: (Child<"string_fragment" | "template_type"> | Leaf | string)[];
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
   * The input of `b.templateType()`: a `template_type`.
   *
   * ```text
   * ${ (primary_type | infer_type) }
   * ```
   */
  export interface TemplateType {
    /** The children, in order. Each is one of `infer_type`, `primary_type` */
    children: (Child<"infer_type" | Kind.PrimaryType> | Leaf | string)[];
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
   * The input of `b.tupleType()`: a `tuple_type`.
   *
   * ```text
   * [ [(required_parameter | optional_parameter | optional_type | rest_type | type) [, (required_parameter | optional_parameter | optional_type…
   * ```
   */
  export interface TupleType {
    /** The children, in order. Each is one of `optional_parameter`, `optional_type`, `required_parameter`, `rest_type`, `type` */
    children?: (
      | Child<
          "optional_parameter" | "optional_type" | "required_parameter" | "rest_type" | Kind.Type
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.typeAliasDeclaration()`: a `type_alias_declaration`.
   *
   * ```text
   * type ‹name› [‹typeParameters›] = ‹value› ;
   * ```
   */
  export interface TypeAliasDeclaration {
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** `type` */
    value: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.typeAnnotation()`: a `type_annotation`.
   *
   * ```text
   * : type
   * ```
   */
  export interface TypeAnnotation {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.typeArguments()`: a `type_arguments`.
   *
   * ```text
   * < type [, type…] [,] >
   * ```
   */
  export interface TypeArguments {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.typeParameter()`: a `type_parameter`.
   *
   * ```text
   * [const] ‹name› [‹constraint›] [‹value›]
   * ```
   */
  export interface TypeParameter {
    /** `constraint` */
    constraint?: Child<"constraint">;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** `default_type` */
    value?: Child<"default_type">;
    /** Prints the `const` keyword. */
    const?: boolean;
  }
  /**
   * The input of `b.typeParameters()`: a `type_parameters`.
   *
   * ```text
   * < type_parameter [, type_parameter…] [,] >
   * ```
   */
  export interface TypeParameters {
    /** The children, in order. Each is `type_parameter` */
    children: Child<"type_parameter">[];
  }
  /**
   * The input of `b.typePredicate()`: a `type_predicate`.
   *
   * ```text
   * ‹name› is ‹type›
   * ```
   */
  export interface TypePredicate {
    /** One of `identifier`, `this` */
    name: Child<"identifier" | "this"> | Leaf | string;
    /** `type` */
    type: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.typePredicateAnnotation()`: a `type_predicate_annotation`.
   *
   * ```text
   * : type_predicate
   * ```
   */
  export interface TypePredicateAnnotation {
    /** The children, in order. Each is `type_predicate` */
    children: Child<"type_predicate">[];
  }
  /**
   * The input of `b.typeQuery()`: a `type_query`.
   *
   * ```text
   * typeof (subscript_expression | member_expression | call_expression | instantiation_expression | identifier | this)
   * ```
   */
  export interface TypeQuery {
    /** The children, in order. Each is one of `call_expression`, `identifier`, `instantiation_expression`, `member_expression`, `subscript_expression`, `this` */
    children: (
      | Child<
          | "call_expression"
          | "identifier"
          | "instantiation_expression"
          | "member_expression"
          | "subscript_expression"
          | "this"
        >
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
    /** One of `expression`, `number` */
    argument: Child<Kind.Expression | "number"> | Leaf | string;
    /** `!`, `+`, `-`, `delete`, `typeof`, `void`, … */
    operator: "!" | "+" | "-" | "delete" | "typeof" | "void" | "~";
  }
  /**
   * The input of `b.unionType()`: a `union_type`.
   *
   * ```text
   * [type] | type
   * ```
   */
  export interface UnionType {
    /** The children, in order. Each is `type` */
    children: (Child<Kind.Type> | Leaf | string)[];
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
   * (‹name› [‹type›] [= ‹value›] | ‹name› ! ‹type›)
   * ```
   */
  export interface VariableDeclarator {
    /** One of `array_pattern`, `identifier`, `object_pattern`. Leave it out for an empty `array_pattern`. */
    name?: Child<"array_pattern" | "identifier" | "object_pattern"> | Leaf | string;
    /** `type_annotation` */
    type?: Child<"type_annotation">;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** Prints the `!` keyword. */
    "!"?: boolean;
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
    /** One of `parenthesized_expression`, `call_expression`, `expression`, `identifier`, `member_expression`, `sequence_expression`, … */
    condition:
      | Child<
          | "parenthesized_expression"
          | "call_expression"
          | Kind.Expression
          | "identifier"
          | "member_expression"
          | "sequence_expression"
          | "type_annotation"
        >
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
    /** One of `parenthesized_expression`, `call_expression`, `expression`, `identifier`, `member_expression`, `sequence_expression`, … */
    object:
      | Child<
          | "parenthesized_expression"
          | "call_expression"
          | Kind.Expression
          | "identifier"
          | "member_expression"
          | "sequence_expression"
          | "type_annotation"
        >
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
   * Builds a `abstract_class_declaration`.
   *
   * ```text
   * [‹decorator›…] abstract class ‹name› [‹typeParameters›] [class_heritage] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `decorator`, `typeParameters`, `children`.
   */
  abstractClassDeclaration(
    input: Input.AbstractClassDeclaration,
  ): Built<"abstract_class_declaration">;
  /**
   * Builds a `abstract_method_signature`.
   *
   * ```text
   * [accessibility_modifier] abstract [override_modifier] [get | set | *] ‹name› [?] [‹typeParameters›] ‹parameters› [‹returnType›]
   * ```
   *
   * Required: `name`.
   * Optional: `parameters`, `returnType`, `typeParameters`, `children`.
   * Keywords: `*`, `?`, `get`, `set`.
   */
  abstractMethodSignature(input: Input.AbstractMethodSignature): Built<"abstract_method_signature">;
  /**
   * A `accessibility_modifier`, from its text.
   *
   * ```text
   * (public | private | protected)
   * ```
   */
  accessibilityModifier(text?: string): Built<"accessibility_modifier">;
  /**
   * Builds a `adding_type_annotation`.
   *
   * ```text
   * +?: type
   * ```
   *
   * Required: `children`.
   */
  addingTypeAnnotation(
    input: Input.AddingTypeAnnotation | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"adding_type_annotation">;
  /**
   * Builds a `ambient_declaration`.
   *
   * ```text
   * declare (declaration | global statement_block | module . property_identifier : type ;)
   * ```
   *
   * Optional: `children`.
   */
  ambientDeclaration(
    input?:
      | Input.AmbientDeclaration
      | (
          | Child<Kind.Declaration | "property_identifier" | "statement_block" | Kind.Type>
          | Leaf
          | string
        )[],
  ): Built<"ambient_declaration">;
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
   * Builds a `array_type`.
   *
   * ```text
   * primary_type [ ]
   * ```
   *
   * Required: `children`.
   */
  arrayType(
    input: Input.ArrayType | (Child<Kind.PrimaryType> | Leaf | string)[],
  ): Built<"array_type">;
  /**
   * Builds a `arrow_function`.
   *
   * ```text
   * [async] (‹parameter› | [‹typeParameters›] ‹parameters› [‹returnType›]) => ‹body›
   * ```
   *
   * Optional: `body`, `parameter`, `parameters`, `returnType`, `typeParameters`.
   * Keywords: `async`.
   */
  arrowFunction(input?: Input.ArrowFunction): Built<"arrow_function">;
  /**
   * Builds a `as_expression`.
   *
   * ```text
   * expression as (const | type)
   * ```
   *
   * Required: `children`.
   * Keywords: `const`.
   */
  asExpression(
    input: Input.AsExpression | (Child<Kind.Expression | Kind.Type> | Leaf | string)[],
  ): Built<"as_expression">;
  /**
   * Builds a `asserts`.
   *
   * ```text
   * asserts (type_predicate | identifier | this)
   * ```
   *
   * Required: `children`.
   */
  asserts(
    input: Input.Asserts | (Child<"identifier" | "this" | "type_predicate"> | Leaf | string)[],
  ): Built<"asserts">;
  /**
   * Builds a `asserts_annotation`.
   *
   * ```text
   * : asserts
   * ```
   *
   * Required: `children`.
   */
  assertsAnnotation(
    input: Input.AssertsAnnotation | Child<"asserts">[],
  ): Built<"asserts_annotation">;
  /**
   * Builds a `assignment_expression`.
   *
   * ```text
   * [using] ‹left› = ‹right›
   * ```
   *
   * Required: `right`.
   * Optional: `left`.
   * Keywords: `using`.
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
   * (‹function› [‹typeArguments›] ‹arguments› | ‹function› ‹arguments› | ‹function› ?. [‹typeArguments›] ‹arguments›)
   * ```
   *
   * Required: `function`.
   * Optional: `arguments`, `typeArguments`.
   */
  callExpression(input: Input.CallExpression): Built<"call_expression">;
  /**
   * Builds a `call_signature`.
   *
   * ```text
   * [‹typeParameters›] ‹parameters› [‹returnType›]
   * ```
   *
   * Optional: `parameters`, `returnType`, `typeParameters`.
   */
  callSignature(input?: Input.CallSignature): Built<"call_signature">;
  /**
   * Builds a `catch_clause`.
   *
   * ```text
   * catch [ ‹parameter› [‹type›] ] ‹body›
   * ```
   *
   * Optional: `body`, `parameter`, `type`.
   */
  catchClause(input?: Input.CatchClause): Built<"catch_clause">;
  /**
   * Builds a `class`.
   *
   * ```text
   * [‹decorator›…] class [‹name›] [‹typeParameters›] [class_heritage] ‹body›
   * ```
   *
   * Optional: `body`, `decorator`, `name`, `typeParameters`, `children`.
   */
  class(input?: Input.Class | Child<"class_heritage">[]): Built<"class">;
  /**
   * Builds a `class_body`.
   *
   * ```text
   * { [([‹decorator›…] method_definition [;] | method_signature , | class_static_block | (abstract_method_signature | index_signature | method_…
   * ```
   *
   * Optional: `decorator`, `children`.
   */
  classBody(
    input?:
      | Input.ClassBody
      | Child<
          | "abstract_method_signature"
          | "class_static_block"
          | "index_signature"
          | "method_definition"
          | "method_signature"
          | "public_field_definition"
        >[],
  ): Built<"class_body">;
  /**
   * Builds a `class_declaration`.
   *
   * ```text
   * [‹decorator›…] class ‹name› [‹typeParameters›] [class_heritage] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `decorator`, `typeParameters`, `children`.
   */
  classDeclaration(input: Input.ClassDeclaration): Built<"class_declaration">;
  /**
   * Builds a `class_heritage`.
   *
   * ```text
   * (extends_clause [implements_clause] | implements_clause)
   * ```
   *
   * Required: `children`.
   */
  classHeritage(
    input: Input.ClassHeritage | Child<"extends_clause" | "implements_clause">[],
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
   * Builds a `conditional_type`.
   *
   * ```text
   * ‹left› extends ‹right› ? ‹consequence› : ‹alternative›
   * ```
   *
   * Required: `alternative`, `consequence`, `left`, `right`.
   */
  conditionalType(input: Input.ConditionalType): Built<"conditional_type">;
  /**
   * Builds a `constraint`.
   *
   * ```text
   * (extends | :) type
   * ```
   *
   * Required: `children`.
   * Keywords: `extends`.
   */
  constraint(input: Input.Constraint | (Child<Kind.Type> | Leaf | string)[]): Built<"constraint">;
  /**
   * Builds a `construct_signature`.
   *
   * ```text
   * [abstract] new [‹typeParameters›] ‹parameters› [‹type›]
   * ```
   *
   * Optional: `parameters`, `type`, `typeParameters`.
   * Keywords: `abstract`.
   */
  constructSignature(input?: Input.ConstructSignature): Built<"construct_signature">;
  /**
   * Builds a `constructor_type`.
   *
   * ```text
   * [abstract] new [‹typeParameters›] ‹parameters› => ‹type›
   * ```
   *
   * Required: `type`.
   * Optional: `parameters`, `typeParameters`.
   * Keywords: `abstract`.
   */
  constructorType(input: Input.ConstructorType): Built<"constructor_type">;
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
   * @ (identifier | member_expression | call_expression | parenthesized_expression)
   * ```
   *
   * Required: `children`.
   */
  decorator(
    input:
      | Input.Decorator
      | (
          | Child<
              | "call_expression"
              | "identifier"
              | "member_expression"
              | "parenthesized_expression"
              | Kind.Expression
              | "sequence_expression"
              | "type_annotation"
            >
          | Leaf
          | string
        )[],
  ): Built<"decorator">;
  /**
   * Builds a `default_type`.
   *
   * ```text
   * = type
   * ```
   *
   * Required: `children`.
   */
  defaultType(
    input: Input.DefaultType | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"default_type">;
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
   * Builds a `enum_assignment`.
   *
   * ```text
   * ‹name› = ‹value›
   * ```
   *
   * Required: `name`, `value`.
   */
  enumAssignment(input: Input.EnumAssignment): Built<"enum_assignment">;
  /**
   * Builds a `enum_body`.
   *
   * ```text
   * { [(‹name› | enum_assignment) [, (‹name› | enum_assignment)…] [,]] }
   * ```
   *
   * Optional: `name`, `children`.
   */
  enumBody(input?: Input.EnumBody | Child<"enum_assignment">[]): Built<"enum_body">;
  /**
   * Builds a `enum_declaration`.
   *
   * ```text
   * [const] enum ‹name› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`.
   * Keywords: `const`.
   */
  enumDeclaration(input: Input.EnumDeclaration): Built<"enum_declaration">;
  /**
   * A `existential_type`, from its text.
   *
   * ```text
   * *
   * ```
   */
  existentialType(text?: string): Built<"existential_type">;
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
   * [type | typeof] ‹name› [as ‹alias›]
   * ```
   *
   * Required: `name`.
   * Optional: `alias`.
   * Keywords: `type`, `typeof`.
   */
  exportSpecifier(input: Input.ExportSpecifier): Built<"export_specifier">;
  /**
   * Builds a `export_statement`.
   *
   * ```text
   * ((export (* from ‹source› | namespace_export from ‹source› | export_clause from ‹source› | export_clause) ; | [‹decorator›…] export (‹decla…
   * ```
   *
   * Optional: `declaration`, `decorator`, `source`, `value`, `children`.
   * Keywords: `*`, `default`, `export`, `from`, `type`.
   */
  exportStatement(
    input?:
      | Input.ExportStatement
      | (
          | Child<"export_clause" | Kind.Expression | "identifier" | "namespace_export">
          | Leaf
          | string
        )[],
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
   * Builds a `extends_clause`.
   *
   * ```text
   * extends ‹value› [‹typeArguments›] [, ‹value› [‹typeArguments›]…]
   * ```
   *
   * Required: `value`.
   * Optional: `typeArguments`.
   */
  extendsClause(input: Input.ExtendsClause): Built<"extends_clause">;
  /**
   * Builds a `extends_type_clause`.
   *
   * ```text
   * extends ‹type› [, ‹type›…]
   * ```
   *
   * Required: `type`.
   */
  extendsTypeClause(input: Input.ExtendsTypeClause): Built<"extends_type_clause">;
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
   * Builds a `flow_maybe_type`.
   *
   * ```text
   * ? primary_type
   * ```
   *
   * Required: `children`.
   */
  flowMaybeType(
    input: Input.FlowMaybeType | (Child<Kind.PrimaryType> | Leaf | string)[],
  ): Built<"flow_maybe_type">;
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
   * ( [(required_parameter | optional_parameter) [, (required_parameter | optional_parameter)…] [,]] )
   * ```
   *
   * Optional: `children`.
   */
  formalParameters(
    input?: Input.FormalParameters | Child<"optional_parameter" | "required_parameter">[],
  ): Built<"formal_parameters">;
  /**
   * Builds a `function_declaration`.
   *
   * ```text
   * [async] function ‹name› [‹typeParameters›] ‹parameters› [‹returnType›] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`, `returnType`, `typeParameters`.
   * Keywords: `async`.
   */
  functionDeclaration(input: Input.FunctionDeclaration): Built<"function_declaration">;
  /**
   * Builds a `function_expression`.
   *
   * ```text
   * [async] function [‹name›] [‹typeParameters›] ‹parameters› [‹returnType›] ‹body›
   * ```
   *
   * Optional: `body`, `name`, `parameters`, `returnType`, `typeParameters`.
   * Keywords: `async`.
   */
  functionExpression(input?: Input.FunctionExpression): Built<"function_expression">;
  /**
   * Builds a `function_signature`.
   *
   * ```text
   * [async] function ‹name› [‹typeParameters›] ‹parameters› [‹returnType›] ;
   * ```
   *
   * Required: `name`.
   * Optional: `parameters`, `returnType`, `typeParameters`.
   * Keywords: `async`.
   */
  functionSignature(input: Input.FunctionSignature): Built<"function_signature">;
  /**
   * Builds a `function_type`.
   *
   * ```text
   * [‹typeParameters›] ‹parameters› => ‹returnType›
   * ```
   *
   * Required: `returnType`.
   * Optional: `parameters`, `typeParameters`.
   */
  functionType(input: Input.FunctionType): Built<"function_type">;
  /**
   * Builds a `generator_function`.
   *
   * ```text
   * [async] function * [‹name›] [‹typeParameters›] ‹parameters› [‹returnType›] ‹body›
   * ```
   *
   * Optional: `body`, `name`, `parameters`, `returnType`, `typeParameters`.
   * Keywords: `async`.
   */
  generatorFunction(input?: Input.GeneratorFunction): Built<"generator_function">;
  /**
   * Builds a `generator_function_declaration`.
   *
   * ```text
   * [async] function * ‹name› [‹typeParameters›] ‹parameters› [‹returnType›] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`, `returnType`, `typeParameters`.
   * Keywords: `async`.
   */
  generatorFunctionDeclaration(
    input: Input.GeneratorFunctionDeclaration,
  ): Built<"generator_function_declaration">;
  /**
   * Builds a `generic_type`.
   *
   * ```text
   * ‹name› ‹typeArguments›
   * ```
   *
   * Required: `name`, `typeArguments`.
   */
  genericType(input: Input.GenericType): Built<"generic_type">;
  /**
   * A `identifier`, from its text.
   *
   * ```text
   * ‹text› [‹text›…]
   * ```
   */
  identifier(text?: string): Built<"identifier">;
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
   * Builds a `implements_clause`.
   *
   * ```text
   * implements type [, type…]
   * ```
   *
   * Required: `children`.
   */
  implementsClause(
    input: Input.ImplementsClause | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"implements_clause">;
  /** A `import`, from its text. */
  import(text?: string): Built<"import">;
  /**
   * Builds a `import_alias`.
   *
   * ```text
   * import identifier = (identifier | nested_identifier) ;
   * ```
   *
   * Required: `children`.
   */
  importAlias(
    input: Input.ImportAlias | (Child<"identifier" | "nested_identifier"> | Leaf | string)[],
  ): Built<"import_alias">;
  /**
   * Builds a `import_attribute`.
   *
   * ```text
   * (with | assert) object
   * ```
   *
   * Optional: `children`.
   * Keywords: `assert`, `with`.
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
   * Builds a `import_require_clause`.
   *
   * ```text
   * identifier = require ( ‹source› )
   * ```
   *
   * Required: `source`, `children`.
   */
  importRequireClause(input: Input.ImportRequireClause): Built<"import_require_clause">;
  /**
   * Builds a `import_specifier`.
   *
   * ```text
   * [type | typeof] (‹name› | ‹name› as ‹alias›)
   * ```
   *
   * Required: `name`.
   * Optional: `alias`.
   * Keywords: `type`, `typeof`.
   */
  importSpecifier(input: Input.ImportSpecifier): Built<"import_specifier">;
  /**
   * Builds a `import_statement`.
   *
   * ```text
   * import [type | typeof] (import_clause from ‹source› | import_require_clause | ‹source›) [import_attribute] ;
   * ```
   *
   * Optional: `source`, `children`.
   * Keywords: `type`, `typeof`.
   */
  importStatement(
    input?:
      | Input.ImportStatement
      | Child<"import_attribute" | "import_clause" | "import_require_clause">[],
  ): Built<"import_statement">;
  /**
   * Builds a `index_signature`.
   *
   * ```text
   * [[‹sign›] readonly] [ (‹name› : ‹indexType› | mapped_type_clause) ] ‹type›
   * ```
   *
   * Required: `type`.
   * Optional: `indexType`, `name`, `sign`, `children`.
   */
  indexSignature(input: Input.IndexSignature): Built<"index_signature">;
  /**
   * Builds a `index_type_query`.
   *
   * ```text
   * keyof primary_type
   * ```
   *
   * Required: `children`.
   */
  indexTypeQuery(
    input: Input.IndexTypeQuery | (Child<Kind.PrimaryType> | Leaf | string)[],
  ): Built<"index_type_query">;
  /**
   * Builds a `infer_type`.
   *
   * ```text
   * infer type_identifier [extends type]
   * ```
   *
   * Required: `children`.
   */
  inferType(
    input: Input.InferType | (Child<Kind.Type | "type_identifier"> | Leaf | string)[],
  ): Built<"infer_type">;
  /**
   * Builds a `instantiation_expression`.
   *
   * ```text
   * expression ‹typeArguments›
   * ```
   *
   * Required: `typeArguments`.
   * Optional: `function`, `children`.
   */
  instantiationExpression(input: Input.InstantiationExpression): Built<"instantiation_expression">;
  /**
   * Builds a `interface_body`.
   *
   * ```text
   * object_type
   * ```
   *
   * Optional: `children`.
   */
  interfaceBody(
    input?:
      | Input.InterfaceBody
      | Child<
          | "call_signature"
          | "construct_signature"
          | "export_statement"
          | "index_signature"
          | "method_signature"
          | "property_signature"
        >[],
  ): Built<"interface_body">;
  /**
   * Builds a `interface_declaration`.
   *
   * ```text
   * interface ‹name› [‹typeParameters›] [extends_type_clause] ‹body›
   * ```
   *
   * Required: `body`, `name`.
   * Optional: `typeParameters`, `children`.
   */
  interfaceDeclaration(input: Input.InterfaceDeclaration): Built<"interface_declaration">;
  /**
   * Builds a `internal_module`.
   *
   * ```text
   * namespace ‹name› [‹body›]
   * ```
   *
   * Required: `name`.
   * Optional: `body`.
   */
  internalModule(input: Input.InternalModule): Built<"internal_module">;
  /**
   * Builds a `intersection_type`.
   *
   * ```text
   * [type] & type
   * ```
   *
   * Required: `children`.
   */
  intersectionType(
    input: Input.IntersectionType | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"intersection_type">;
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
   * Required: `closeTag`, `openTag`.
   * Optional: `children`.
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
   * < [(‹name› | ‹name› [‹typeArguments›]) [‹attribute›…]] >
   * ```
   *
   * Optional: `attribute`, `name`, `typeArguments`.
   */
  jsxOpeningElement(input?: Input.JsxOpeningElement): Built<"jsx_opening_element">;
  /**
   * Builds a `jsx_self_closing_element`.
   *
   * ```text
   * < [(‹name› | ‹name› [‹typeArguments›]) [‹attribute›…]] />
   * ```
   *
   * Optional: `attribute`, `name`, `typeArguments`.
   */
  jsxSelfClosingElement(input?: Input.JsxSelfClosingElement): Built<"jsx_self_closing_element">;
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
   * Builds a `literal_type`.
   *
   * ```text
   * (unary_expression | number | string | true | false | null | undefined)
   * ```
   *
   * Required: `children`.
   */
  literalType(
    input:
      | Input.LiteralType
      | (
          | Child<
              "false" | "null" | "number" | "string" | "true" | "unary_expression" | "undefined"
            >
          | Leaf
          | string
        )[],
  ): Built<"literal_type">;
  /**
   * Builds a `lookup_type`.
   *
   * ```text
   * primary_type [ type ]
   * ```
   *
   * Required: `children`.
   */
  lookupType(input: Input.LookupType | (Child<Kind.Type> | Leaf | string)[]): Built<"lookup_type">;
  /**
   * Builds a `mapped_type_clause`.
   *
   * ```text
   * ‹name› in ‹type› [as ‹alias›]
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `alias`.
   */
  mappedTypeClause(input: Input.MappedTypeClause): Built<"mapped_type_clause">;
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
   * [accessibility_modifier] [static] [override_modifier] [readonly] [async] [get | set | *] ‹name› [?] [‹typeParameters›] ‹parameters› [‹retur…
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`, `returnType`, `typeParameters`, `children`.
   * Keywords: `*`, `?`, `async`, `get`, `readonly`, `set`, `static`.
   */
  methodDefinition(input: Input.MethodDefinition): Built<"method_definition">;
  /**
   * Builds a `method_signature`.
   *
   * ```text
   * [accessibility_modifier] [static] [override_modifier] [readonly] [async] [get | set | *] ‹name› [?] [‹typeParameters›] ‹parameters› [‹retur…
   * ```
   *
   * Required: `name`.
   * Optional: `parameters`, `returnType`, `typeParameters`, `children`.
   * Keywords: `*`, `?`, `async`, `get`, `readonly`, `set`, `static`.
   */
  methodSignature(input: Input.MethodSignature): Built<"method_signature">;
  /**
   * Builds a `module`.
   *
   * ```text
   * module ‹name› [‹body›]
   * ```
   *
   * Required: `name`.
   * Optional: `body`.
   */
  module(input: Input.Module): Built<"module">;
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
   * * as (identifier | string)
   * ```
   *
   * Required: `children`.
   */
  namespaceExport(
    input: Input.NamespaceExport | (Child<"identifier" | "string"> | Leaf | string)[],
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
   * Builds a `nested_identifier`.
   *
   * ```text
   * ‹object› . ‹property›
   * ```
   *
   * Required: `object`, `property`.
   */
  nestedIdentifier(input: Input.NestedIdentifier): Built<"nested_identifier">;
  /**
   * Builds a `nested_type_identifier`.
   *
   * ```text
   * ‹module› . ‹name›
   * ```
   *
   * Required: `module`, `name`.
   */
  nestedTypeIdentifier(input: Input.NestedTypeIdentifier): Built<"nested_type_identifier">;
  /**
   * Builds a `new_expression`.
   *
   * ```text
   * new ‹constructor› [‹typeArguments›] [‹arguments›]
   * ```
   *
   * Required: `constructor`.
   * Optional: `arguments`, `typeArguments`.
   */
  newExpression(input: Input.NewExpression): Built<"new_expression">;
  /**
   * Builds a `non_null_expression`.
   *
   * ```text
   * expression !
   * ```
   *
   * Required: `children`.
   */
  nonNullExpression(
    input: Input.NonNullExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"non_null_expression">;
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
   * Builds a `object_type`.
   *
   * ```text
   * ({ | {|) [[, | ;] (export_statement | property_signature | call_signature | construct_signature | index_signature | method_signature) [(, |…
   * ```
   *
   * Optional: `children`.
   */
  objectType(
    input?:
      | Input.ObjectType
      | Child<
          | "call_signature"
          | "construct_signature"
          | "export_statement"
          | "index_signature"
          | "method_signature"
          | "property_signature"
        >[],
  ): Built<"object_type">;
  /**
   * Builds a `omitting_type_annotation`.
   *
   * ```text
   * -?: type
   * ```
   *
   * Required: `children`.
   */
  omittingTypeAnnotation(
    input: Input.OmittingTypeAnnotation | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"omitting_type_annotation">;
  /**
   * Builds a `opting_type_annotation`.
   *
   * ```text
   * ?: type
   * ```
   *
   * Required: `children`.
   */
  optingTypeAnnotation(
    input: Input.OptingTypeAnnotation | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"opting_type_annotation">;
  /**
   * A `optional_chain`, from its text.
   *
   * ```text
   * ?.
   * ```
   */
  optionalChain(text?: string): Built<"optional_chain">;
  /**
   * Builds a `optional_parameter`.
   *
   * ```text
   * [‹decorator›…] [accessibility_modifier] [override_modifier] [readonly] ‹pattern› ? [‹type›] [= ‹value›]
   * ```
   *
   * Optional: `decorator`, `name`, `pattern`, `type`, `value`, `children`.
   * Keywords: `readonly`.
   */
  optionalParameter(
    input?:
      | Input.OptionalParameter
      | (Child<"accessibility_modifier" | "override_modifier"> | Leaf | string)[],
  ): Built<"optional_parameter">;
  /**
   * Builds a `optional_type`.
   *
   * ```text
   * type ?
   * ```
   *
   * Required: `children`.
   */
  optionalType(
    input: Input.OptionalType | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"optional_type">;
  /**
   * A `override_modifier`, from its text.
   *
   * ```text
   * override
   * ```
   */
  overrideModifier(text?: string): Built<"override_modifier">;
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
   * ( (expression [‹type›] | sequence_expression) )
   * ```
   *
   * Required: `children`.
   * Optional: `type`.
   */
  parenthesizedExpression(
    input:
      | Input.ParenthesizedExpression
      | (
          | Child<
              | "call_expression"
              | Kind.Expression
              | "identifier"
              | "member_expression"
              | "sequence_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"parenthesized_expression">;
  /**
   * Builds a `parenthesized_type`.
   *
   * ```text
   * ( type )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedType(
    input: Input.ParenthesizedType | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"parenthesized_type">;
  /**
   * A `predefined_type`, from its text.
   *
   * ```text
   * (any | number | boolean | string | symbol | unique symbol | void | unknown | never | object)
   * ```
   */
  predefinedType(text?: string): Built<"predefined_type">;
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
   * Builds a `property_signature`.
   *
   * ```text
   * [accessibility_modifier] [static] [override_modifier] [readonly] ‹name› [?] [‹type›]
   * ```
   *
   * Required: `name`.
   * Optional: `type`, `children`.
   * Keywords: `?`, `readonly`, `static`.
   */
  propertySignature(input: Input.PropertySignature): Built<"property_signature">;
  /**
   * Builds a `public_field_definition`.
   *
   * ```text
   * [‹decorator›…] [declare [accessibility_modifier] | accessibility_modifier [declare]] ([static] [override_modifier] [readonly] | [abstract] …
   * ```
   *
   * Required: `name`.
   * Optional: `decorator`, `type`, `value`, `children`.
   * Keywords: `!`, `?`, `abstract readonly`, `accessor`, `declare`, `readonly`, `readonly abstract`, `static`.
   */
  publicFieldDefinition(input: Input.PublicFieldDefinition): Built<"public_field_definition">;
  /**
   * Builds a `readonly_type`.
   *
   * ```text
   * readonly type
   * ```
   *
   * Required: `children`.
   */
  readonlyType(
    input: Input.ReadonlyType | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"readonly_type">;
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
   * Builds a `required_parameter`.
   *
   * ```text
   * [‹decorator›…] [accessibility_modifier] [override_modifier] [readonly] ‹pattern› [‹type›] [= ‹value›]
   * ```
   *
   * Optional: `decorator`, `name`, `pattern`, `type`, `value`, `children`.
   * Keywords: `readonly`.
   */
  requiredParameter(
    input?:
      | Input.RequiredParameter
      | (Child<"accessibility_modifier" | "override_modifier"> | Leaf | string)[],
  ): Built<"required_parameter">;
  /**
   * Builds a `rest_pattern`.
   *
   * ```text
   * ... ((member_expression | subscript_expression | (undefined | identifier) | identifier | (object_pattern | array_pattern)) | non_null_expre…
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
              | "non_null_expression"
              | "object_pattern"
              | "subscript_expression"
              | "undefined"
            >
          | Leaf
          | string
        )[],
  ): Built<"rest_pattern">;
  /**
   * Builds a `rest_type`.
   *
   * ```text
   * ... type
   * ```
   *
   * Required: `children`.
   */
  restType(input: Input.RestType | (Child<Kind.Type> | Leaf | string)[]): Built<"rest_type">;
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
   * Builds a `satisfies_expression`.
   *
   * ```text
   * expression satisfies type
   * ```
   *
   * Required: `children`.
   */
  satisfiesExpression(
    input: Input.SatisfiesExpression | (Child<Kind.Expression | Kind.Type> | Leaf | string)[],
  ): Built<"satisfies_expression">;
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
   * Builds a `template_literal_type`.
   *
   * ```text
   * ` [(string_fragment | template_type)…] `
   * ```
   *
   * Optional: `children`.
   */
  templateLiteralType(
    input?:
      | Input.TemplateLiteralType
      | (Child<"string_fragment" | "template_type"> | Leaf | string)[],
  ): Built<"template_literal_type">;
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
   * Builds a `template_type`.
   *
   * ```text
   * ${ (primary_type | infer_type) }
   * ```
   *
   * Required: `children`.
   */
  templateType(
    input: Input.TemplateType | (Child<"infer_type" | Kind.PrimaryType> | Leaf | string)[],
  ): Built<"template_type">;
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
   * Builds a `tuple_type`.
   *
   * ```text
   * [ [(required_parameter | optional_parameter | optional_type | rest_type | type) [, (required_parameter | optional_parameter | optional_type…
   * ```
   *
   * Optional: `children`.
   */
  tupleType(
    input?:
      | Input.TupleType
      | (
          | Child<
              | "optional_parameter"
              | "optional_type"
              | "required_parameter"
              | "rest_type"
              | Kind.Type
            >
          | Leaf
          | string
        )[],
  ): Built<"tuple_type">;
  /**
   * Builds a `type_alias_declaration`.
   *
   * ```text
   * type ‹name› [‹typeParameters›] = ‹value› ;
   * ```
   *
   * Required: `name`, `value`.
   * Optional: `typeParameters`.
   */
  typeAliasDeclaration(input: Input.TypeAliasDeclaration): Built<"type_alias_declaration">;
  /**
   * Builds a `type_annotation`.
   *
   * ```text
   * : type
   * ```
   *
   * Required: `children`.
   */
  typeAnnotation(
    input: Input.TypeAnnotation | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"type_annotation">;
  /**
   * Builds a `type_arguments`.
   *
   * ```text
   * < type [, type…] [,] >
   * ```
   *
   * Required: `children`.
   */
  typeArguments(
    input: Input.TypeArguments | (Child<Kind.Type> | Leaf | string)[],
  ): Built<"type_arguments">;
  /**
   * Builds a `type_parameter`.
   *
   * ```text
   * [const] ‹name› [‹constraint›] [‹value›]
   * ```
   *
   * Required: `name`.
   * Optional: `constraint`, `value`.
   * Keywords: `const`.
   */
  typeParameter(input: Input.TypeParameter): Built<"type_parameter">;
  /**
   * Builds a `type_parameters`.
   *
   * ```text
   * < type_parameter [, type_parameter…] [,] >
   * ```
   *
   * Required: `children`.
   */
  typeParameters(input: Input.TypeParameters | Child<"type_parameter">[]): Built<"type_parameters">;
  /**
   * Builds a `type_predicate`.
   *
   * ```text
   * ‹name› is ‹type›
   * ```
   *
   * Required: `name`, `type`.
   */
  typePredicate(input: Input.TypePredicate): Built<"type_predicate">;
  /**
   * Builds a `type_predicate_annotation`.
   *
   * ```text
   * : type_predicate
   * ```
   *
   * Required: `children`.
   */
  typePredicateAnnotation(
    input: Input.TypePredicateAnnotation | Child<"type_predicate">[],
  ): Built<"type_predicate_annotation">;
  /**
   * Builds a `type_query`.
   *
   * ```text
   * typeof (subscript_expression | member_expression | call_expression | instantiation_expression | identifier | this)
   * ```
   *
   * Required: `children`.
   */
  typeQuery(
    input:
      | Input.TypeQuery
      | (
          | Child<
              | "call_expression"
              | "identifier"
              | "instantiation_expression"
              | "member_expression"
              | "subscript_expression"
              | "this"
            >
          | Leaf
          | string
        )[],
  ): Built<"type_query">;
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
   * Builds a `union_type`.
   *
   * ```text
   * [type] | type
   * ```
   *
   * Required: `children`.
   */
  unionType(input: Input.UnionType | (Child<Kind.Type> | Leaf | string)[]): Built<"union_type">;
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
   * (‹name› [‹type›] [= ‹value›] | ‹name› ! ‹type›)
   * ```
   *
   * Optional: `name`, `type`, `value`.
   * Keywords: `!`.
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
   * (identifier | (declare | namespace | type | public | private | protected | override | readonly | module | any | number | boolean | string |…
   * ```
   */
  shorthandPropertyIdentifier(text?: string): Built<"shorthand_property_identifier">;
  /**
   * A `shorthand_property_identifier_pattern`, from its text.
   *
   * ```text
   * (identifier | (declare | namespace | type | public | private | protected | override | readonly | module | any | number | boolean | string |…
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
  /**
   * A `this_type`, from its text.
   *
   * ```text
   * this
   * ```
   */
  thisType(text?: string): Built<"this_type">;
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
  /** A `undefined`, from its text. */
  undefined(text?: string): Built<"undefined">;
}
