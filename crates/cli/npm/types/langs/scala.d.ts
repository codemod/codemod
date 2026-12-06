// Auto-generated from tree-sitter-scala
/* eslint-disable */
/* prettier-ignore */
type scalaTypes = {"_definition":{"type":"_definition","named":true,"subtypes":[{"type":"class_definition","named":true},{"type":"enum_definition","named":true},{"type":"export_declaration","named":true},{"type":"extension_definition","named":true},{"type":"function_declaration","named":true},{"type":"function_definition","named":true},{"type":"given_definition","named":true},{"type":"import_declaration","named":true},{"type":"object_definition","named":true},{"type":"trait_definition","named":true},{"type":"type_definition","named":true},{"type":"val_declaration","named":true},{"type":"val_definition","named":true},{"type":"var_declaration","named":true},{"type":"var_definition","named":true}]},"_pattern":{"type":"_pattern","named":true,"subtypes":[{"type":"alternative_pattern","named":true},{"type":"boolean_literal","named":true},{"type":"capture_pattern","named":true},{"type":"case_class_pattern","named":true},{"type":"character_literal","named":true},{"type":"floating_point_literal","named":true},{"type":"given_pattern","named":true},{"type":"identifier","named":true},{"type":"infix_pattern","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"quote_expression","named":true},{"type":"repeat_pattern","named":true},{"type":"stable_identifier","named":true},{"type":"string","named":true},{"type":"tuple_pattern","named":true},{"type":"typed_pattern","named":true},{"type":"wildcard","named":true}]},"expression":{"type":"expression","named":true,"subtypes":[{"type":"ascription_expression","named":true},{"type":"assignment_expression","named":true},{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"do_while_expression","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"for_expression","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"if_expression","named":true},{"type":"infix_expression","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"lambda_expression","named":true},{"type":"macro_body","named":true},{"type":"match_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"postfix_expression","named":true},{"type":"prefix_expression","named":true},{"type":"quote_expression","named":true},{"type":"return_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"throw_expression","named":true},{"type":"try_expression","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"while_expression","named":true},{"type":"wildcard","named":true}]},"access_modifier":{"type":"access_modifier","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"access_qualifier","named":true}]}},"access_qualifier":{"type":"access_qualifier","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]}},"alternative_pattern":{"type":"alternative_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_pattern","named":true}]}},"annotated_type":{"type":"annotated_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotation","named":true},{"type":"generic_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]}},"annotation":{"type":"annotation","named":true,"fields":{"arguments":{"multiple":true,"required":false,"types":[{"type":"arguments","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"generic_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]}}},"arguments":{"type":"arguments","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}},"arrow_renamed_identifier":{"type":"arrow_renamed_identifier","named":true,"fields":{"alias":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"wildcard","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]}}},"as_renamed_identifier":{"type":"as_renamed_identifier","named":true,"fields":{"alias":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"wildcard","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]}}},"ascription_expression":{"type":"ascription_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"annotation","named":true},{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"compound_type","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"function_type","named":true},{"type":"generic_function","named":true},{"type":"generic_type","named":true},{"type":"identifier","named":true},{"type":"infix_expression","named":true},{"type":"infix_type","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"lazy_parameter_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"postfix_expression","named":true},{"type":"prefix_expression","named":true},{"type":"projected_type","named":true},{"type":"quote_expression","named":true},{"type":"repeated_parameter_type","named":true},{"type":"singleton_type","named":true},{"type":"splice_expression","named":true},{"type":"stable_type_identifier","named":true},{"type":"string","named":true},{"type":"structural_type","named":true},{"type":"tuple_expression","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]}},"assignment_expression":{"type":"assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"prefix_expression","named":true},{"type":"quote_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"binding":{"type":"binding","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"lazy_parameter_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"repeated_parameter_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"wildcard","named":true}]}},"bindings":{"type":"bindings","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"binding","named":true}]}},"block":{"type":"block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"expression","named":true}]}},"block_comment":{"type":"block_comment","named":true,"fields":{}},"boolean_literal":{"type":"boolean_literal","named":true,"fields":{}},"call_expression":{"type":"call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"arguments","named":true},{"type":"block","named":true},{"type":"case_block","named":true},{"type":"colon_argument","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"infix_expression","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"postfix_expression","named":true},{"type":"prefix_expression","named":true},{"type":"quote_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]}}},"capture_pattern":{"type":"capture_pattern","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"wildcard","named":true}]},"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]}}},"case_block":{"type":"case_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"case_clause","named":true}]}},"case_class_pattern":{"type":"case_class_pattern","named":true,"fields":{"pattern":{"multiple":true,"required":false,"types":[{"type":"_pattern","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"stable_type_identifier","named":true},{"type":"type_identifier","named":true}]}}},"case_clause":{"type":"case_clause","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"expression","named":true}]},"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"guard","named":true}]}},"catch_clause":{"type":"catch_clause","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"pattern":{"multiple":false,"required":false,"types":[{"type":"_pattern","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"guard","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]}},"class_definition":{"type":"class_definition","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"template_body","named":true}]},"class_parameters":{"multiple":true,"required":false,"types":[{"type":"class_parameters","named":true}]},"derive":{"multiple":false,"required":false,"types":[{"type":"derives_clause","named":true}]},"extend":{"multiple":false,"required":false,"types":[{"type":"extends_clause","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"access_modifier","named":true},{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"class_parameter":{"type":"class_parameter","named":true,"fields":{"default_value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"lazy_parameter_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"repeated_parameter_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"class_parameters":{"type":"class_parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"class_parameter","named":true}]}},"colon_argument":{"type":"colon_argument","named":true,"fields":{"lambda_start":{"multiple":true,"required":false,"types":[{"type":"bindings","named":true},{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]}},"comment":{"type":"comment","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"using_directive","named":true}]}},"compilation_unit":{"type":"compilation_unit","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"comment","named":true},{"type":"expression","named":true},{"type":"package_clause","named":true},{"type":"package_object","named":true}]}},"compound_type":{"type":"compound_type","named":true,"fields":{"base":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"generic_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]},"extra":{"multiple":true,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"generic_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"refinement","named":true}]}},"context_bound":{"type":"context_bound","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}}},"contravariant_type_parameter":{"type":"contravariant_type_parameter","named":true,"fields":{"bound":{"multiple":true,"required":false,"types":[{"type":"context_bound","named":true},{"type":"lower_bound","named":true},{"type":"upper_bound","named":true},{"type":"view_bound","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"wildcard","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"covariant_type_parameter":{"type":"covariant_type_parameter","named":true,"fields":{"bound":{"multiple":true,"required":false,"types":[{"type":"context_bound","named":true},{"type":"lower_bound","named":true},{"type":"upper_bound","named":true},{"type":"view_bound","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"wildcard","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"derives_clause":{"type":"derives_clause","named":true,"fields":{"type":{"multiple":true,"required":true,"types":[{"type":"stable_type_identifier","named":true},{"type":"type_identifier","named":true}]}}},"do_while_expression":{"type":"do_while_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"enum_body":{"type":"enum_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"enum_case_definitions","named":true},{"type":"expression","named":true}]}},"enum_case_definitions":{"type":"enum_case_definitions","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotation","named":true},{"type":"full_enum_case","named":true},{"type":"simple_enum_case","named":true}]}},"enum_definition":{"type":"enum_definition","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"enum_body","named":true}]},"class_parameters":{"multiple":true,"required":false,"types":[{"type":"class_parameters","named":true}]},"derive":{"multiple":false,"required":false,"types":[{"type":"derives_clause","named":true}]},"extend":{"multiple":false,"required":false,"types":[{"type":"extends_clause","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"access_modifier","named":true},{"type":"annotation","named":true}]}},"enumerator":{"type":"enumerator","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_pattern","named":true},{"type":"expression","named":true},{"type":"guard","named":true}]}},"enumerators":{"type":"enumerators","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"enumerator","named":true}]}},"export_declaration":{"type":"export_declaration","named":true,"fields":{"path":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"as_renamed_identifier","named":true},{"type":"namespace_selectors","named":true},{"type":"namespace_wildcard","named":true}]}},"extends_clause":{"type":"extends_clause","named":true,"fields":{"arguments":{"multiple":true,"required":false,"types":[{"type":"arguments","named":true}]},"type":{"multiple":true,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"arguments","named":true},{"type":"compound_type","named":true},{"type":"generic_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"arguments","named":true}]}},"extension_definition":{"type":"extension_definition","named":true,"fields":{"body":{"multiple":true,"required":true,"types":[{"type":"_definition","named":true},{"type":"expression","named":true}]},"parameters":{"multiple":true,"required":false,"types":[{"type":"parameters","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"field_expression":{"type":"field_expression","named":true,"fields":{"field":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"quote_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]}}},"finally_clause":{"type":"finally_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]}},"for_expression":{"type":"for_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]},"enumerators":{"multiple":true,"required":true,"types":[{"type":"enumerators","named":true}]}}},"full_enum_case":{"type":"full_enum_case","named":true,"fields":{"class_parameters":{"multiple":true,"required":true,"types":[{"type":"class_parameters","named":true}]},"extend":{"multiple":false,"required":false,"types":[{"type":"extends_clause","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"function_declaration":{"type":"function_declaration","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"parameters":{"multiple":true,"required":false,"types":[{"type":"parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"function_definition":{"type":"function_definition","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"parameters":{"multiple":true,"required":false,"types":[{"type":"parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"function_type":{"type":"function_type","named":true,"fields":{"parameter_types":{"multiple":false,"required":true,"types":[{"type":"parameter_types","named":true}]},"return_type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}}},"generic_function":{"type":"generic_function","named":true,"fields":{"function":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"type_arguments":{"multiple":false,"required":true,"types":[{"type":"type_arguments","named":true}]}}},"generic_type":{"type":"generic_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"generic_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]},"type_arguments":{"multiple":false,"required":true,"types":[{"type":"type_arguments","named":true}]}}},"given_definition":{"type":"given_definition","named":true,"fields":{"arguments":{"multiple":false,"required":false,"types":[{"type":"arguments","named":true}]},"body":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true},{"type":"with_template_body","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"parameters":{"multiple":true,"required":false,"types":[{"type":"parameters","named":true}]},"return_type":{"multiple":true,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"arguments","named":true},{"type":"compound_type","named":true},{"type":"generic_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true},{"type":"with_template_body","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"given_pattern":{"type":"given_pattern","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}}},"guard":{"type":"guard","named":true,"fields":{"condition":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"infix_expression","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"postfix_expression","named":true},{"type":"prefix_expression","named":true},{"type":"quote_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]}}},"identifier":{"type":"identifier","named":true,"fields":{}},"identifiers":{"type":"identifiers","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]}},"if_expression":{"type":"if_expression","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]},"condition":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"inline_modifier","named":true}]}},"import_declaration":{"type":"import_declaration","named":true,"fields":{"path":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"as_renamed_identifier","named":true},{"type":"namespace_selectors","named":true},{"type":"namespace_wildcard","named":true}]}},"import_selectors":{"type":"import_selectors","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"arrow_renamed_identifier","named":true},{"type":"as_renamed_identifier","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"identifier","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"namespace_wildcard","named":true},{"type":"operator_identifier","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"indented_block":{"type":"indented_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"expression","named":true}]}},"indented_cases":{"type":"indented_cases","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"case_clause","named":true}]}},"infix_expression":{"type":"infix_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"infix_expression","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"prefix_expression","named":true},{"type":"quote_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]},"operator":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"right":{"multiple":true,"required":true,"types":[{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"colon_argument","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"prefix_expression","named":true},{"type":"quote_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]}}},"infix_modifier":{"type":"infix_modifier","named":true,"fields":{}},"infix_pattern":{"type":"infix_pattern","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]},"operator":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]}}},"infix_type":{"type":"infix_type","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]},"operator":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]}}},"inline_modifier":{"type":"inline_modifier","named":true,"fields":{}},"instance_expression":{"type":"instance_expression","named":true,"fields":{"arguments":{"multiple":false,"required":false,"types":[{"type":"arguments","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"generic_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"template_body","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]}},"interpolated_string":{"type":"interpolated_string","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"interpolation","named":true}]}},"interpolated_string_expression":{"type":"interpolated_string_expression","named":true,"fields":{"interpolator":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"interpolated_string","named":true}]}},"interpolation":{"type":"interpolation","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"identifier","named":true}]}},"lambda_expression":{"type":"lambda_expression","named":true,"fields":{"parameters":{"multiple":true,"required":true,"types":[{"type":"bindings","named":true},{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]}},"lazy_parameter_type":{"type":"lazy_parameter_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}}},"literal_type":{"type":"literal_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"boolean_literal","named":true},{"type":"character_literal","named":true},{"type":"floating_point_literal","named":true},{"type":"integer_literal","named":true},{"type":"string","named":true}]}},"lower_bound":{"type":"lower_bound","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}}},"macro_body":{"type":"macro_body","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"infix_expression","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"prefix_expression","named":true},{"type":"quote_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]}},"match_expression":{"type":"match_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"case_block","named":true},{"type":"indented_cases","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"inline_modifier","named":true}]}},"match_type":{"type":"match_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_case_clause","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]}},"modifiers":{"type":"modifiers","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"access_modifier","named":true},{"type":"infix_modifier","named":true},{"type":"inline_modifier","named":true},{"type":"open_modifier","named":true},{"type":"transparent_modifier","named":true}]}},"namespace_selectors":{"type":"namespace_selectors","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"arrow_renamed_identifier","named":true},{"type":"as_renamed_identifier","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"identifier","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"namespace_wildcard","named":true},{"type":"operator_identifier","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"namespace_wildcard":{"type":"namespace_wildcard","named":true,"fields":{}},"object_definition":{"type":"object_definition","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"template_body","named":true}]},"derive":{"multiple":false,"required":false,"types":[{"type":"derives_clause","named":true}]},"extend":{"multiple":false,"required":false,"types":[{"type":"extends_clause","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"opaque_modifier":{"type":"opaque_modifier","named":true,"fields":{}},"open_modifier":{"type":"open_modifier","named":true,"fields":{}},"package_clause":{"type":"package_clause","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"template_body","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"package_identifier","named":true}]}}},"package_identifier":{"type":"package_identifier","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]}},"package_object":{"type":"package_object","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"template_body","named":true}]},"derive":{"multiple":false,"required":false,"types":[{"type":"derives_clause","named":true}]},"extend":{"multiple":false,"required":false,"types":[{"type":"extends_clause","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]}}},"parameter":{"type":"parameter","named":true,"fields":{"default_value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"lazy_parameter_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"repeated_parameter_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"inline_modifier","named":true}]}},"parameter_types":{"type":"parameter_types","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"lazy_parameter_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"repeated_parameter_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"parameters":{"type":"parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"lazy_parameter_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"parameter","named":true},{"type":"projected_type","named":true},{"type":"repeated_parameter_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"postfix_expression":{"type":"postfix_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"infix_expression","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"prefix_expression","named":true},{"type":"quote_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]}},"prefix_expression":{"type":"prefix_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"boolean_literal","named":true},{"type":"call_expression","named":true},{"type":"case_block","named":true},{"type":"character_literal","named":true},{"type":"field_expression","named":true},{"type":"floating_point_literal","named":true},{"type":"generic_function","named":true},{"type":"identifier","named":true},{"type":"instance_expression","named":true},{"type":"integer_literal","named":true},{"type":"interpolated_string_expression","named":true},{"type":"null_literal","named":true},{"type":"operator_identifier","named":true},{"type":"parenthesized_expression","named":true},{"type":"quote_expression","named":true},{"type":"splice_expression","named":true},{"type":"string","named":true},{"type":"tuple_expression","named":true},{"type":"unit","named":true},{"type":"wildcard","named":true}]}},"projected_type":{"type":"projected_type","named":true,"fields":{"selector":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"generic_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]}}},"quote_expression":{"type":"quote_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"expression","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true}]}},"refinement":{"type":"refinement","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"expression","named":true},{"type":"self_type","named":true}]}},"repeat_pattern":{"type":"repeat_pattern","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]}}},"repeated_parameter_type":{"type":"repeated_parameter_type","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}}},"return_expression":{"type":"return_expression","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"self_type":{"type":"self_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"identifier","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"operator_identifier","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"simple_enum_case":{"type":"simple_enum_case","named":true,"fields":{"extend":{"multiple":false,"required":false,"types":[{"type":"extends_clause","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]}}},"singleton_type":{"type":"singleton_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"stable_identifier","named":true}]}},"splice_expression":{"type":"splice_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"expression","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true}]}},"stable_identifier":{"type":"stable_identifier","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"stable_identifier","named":true}]}},"stable_type_identifier":{"type":"stable_type_identifier","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"stable_identifier","named":true},{"type":"type_identifier","named":true}]}},"string":{"type":"string","named":true,"fields":{}},"structural_type":{"type":"structural_type","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"expression","named":true},{"type":"self_type","named":true}]}},"template_body":{"type":"template_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"expression","named":true},{"type":"self_type","named":true}]}},"throw_expression":{"type":"throw_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"trait_definition":{"type":"trait_definition","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"template_body","named":true}]},"class_parameters":{"multiple":true,"required":false,"types":[{"type":"class_parameters","named":true}]},"derive":{"multiple":false,"required":false,"types":[{"type":"derives_clause","named":true}]},"extend":{"multiple":false,"required":false,"types":[{"type":"extends_clause","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"access_modifier","named":true},{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"transparent_modifier":{"type":"transparent_modifier","named":true,"fields":{}},"try_expression":{"type":"try_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"catch_clause","named":true},{"type":"finally_clause","named":true}]}},"tuple_expression":{"type":"tuple_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"tuple_pattern":{"type":"tuple_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_pattern","named":true}]}},"tuple_type":{"type":"tuple_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"type_arguments":{"type":"type_arguments","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"type_case_clause":{"type":"type_case_clause","named":true,"fields":{"body":{"multiple":true,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]},"return_type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"wildcard","named":true}]}},"type_definition":{"type":"type_definition","named":true,"fields":{"bound":{"multiple":true,"required":false,"types":[{"type":"lower_bound","named":true},{"type":"upper_bound","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"type_identifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true},{"type":"opaque_modifier","named":true}]}},"type_lambda":{"type":"type_lambda","named":true,"fields":{"bound":{"multiple":true,"required":false,"types":[{"type":"context_bound","named":true},{"type":"lower_bound","named":true},{"type":"upper_bound","named":true},{"type":"view_bound","named":true}]},"name":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"wildcard","named":true}]},"return_type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]},"type_parameters":{"multiple":true,"required":false,"types":[{"type":"type_parameters","named":true}]}}},"type_parameters":{"type":"type_parameters","named":true,"fields":{"bound":{"multiple":true,"required":false,"types":[{"type":"context_bound","named":true},{"type":"lower_bound","named":true},{"type":"upper_bound","named":true},{"type":"view_bound","named":true}]},"name":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true},{"type":"wildcard","named":true}]},"type_parameters":{"multiple":true,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"contravariant_type_parameter","named":true},{"type":"covariant_type_parameter","named":true},{"type":"type_lambda","named":true}]}},"typed_pattern":{"type":"typed_pattern","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}}},"unit":{"type":"unit","named":true,"fields":{}},"upper_bound":{"type":"upper_bound","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}}},"using_directive":{"type":"using_directive","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"using_directive_key","named":true},{"type":"using_directive_value","named":true}]}},"val_declaration":{"type":"val_declaration","named":true,"fields":{"name":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"val_definition":{"type":"val_definition","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true},{"type":"identifiers","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"var_declaration":{"type":"var_declaration","named":true,"fields":{"name":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"operator_identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"var_definition":{"type":"var_definition","named":true,"fields":{"pattern":{"multiple":false,"required":true,"types":[{"type":"_pattern","named":true},{"type":"identifiers","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"modifiers","named":true}]}},"view_bound":{"type":"view_bound","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"annotated_type","named":true},{"type":"compound_type","named":true},{"type":"function_type","named":true},{"type":"generic_type","named":true},{"type":"infix_type","named":true},{"type":"literal_type","named":true},{"type":"match_type","named":true},{"type":"projected_type","named":true},{"type":"singleton_type","named":true},{"type":"stable_type_identifier","named":true},{"type":"structural_type","named":true},{"type":"tuple_type","named":true},{"type":"type_identifier","named":true},{"type":"type_lambda","named":true},{"type":"wildcard","named":true}]}}},"while_expression":{"type":"while_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]},"condition":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"indented_block","named":true},{"type":"indented_cases","named":true}]}}},"wildcard":{"type":"wildcard","named":true,"fields":{}},"with_template_body":{"type":"with_template_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_definition","named":true},{"type":"expression","named":true},{"type":"self_type","named":true}]}},"character_literal":{"type":"character_literal","named":true},"floating_point_literal":{"type":"floating_point_literal","named":true},"integer_literal":{"type":"integer_literal","named":true},"null_literal":{"type":"null_literal","named":true},"operator_identifier":{"type":"operator_identifier","named":true},"using_directive_key":{"type":"using_directive_key","named":true},"using_directive_value":{"type":"using_directive_value","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = scalaTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "boolean_literal"
  | "end_marker"
  | "identifier"
  | "namespace_wildcard"
  | "operator_identifier"
  | "unit"
  | "wildcard"
  | "block_comment"
  | "capture_variable"
  | "character_literal"
  | "consume_modifier"
  | "erased_modifier"
  | "escape_sequence"
  | "floating_point_literal"
  | "infix_modifier"
  | "inline_modifier"
  | "integer_literal"
  | "into_modifier"
  | "null_literal"
  | "opaque_modifier"
  | "open_modifier"
  | "tracked_modifier"
  | "transparent_modifier"
  | "type_identifier"
  | "update_modifier"
  | "using_directive_key"
  | "using_directive_value"
  | "xml_cdata"
  | "xml_comment"
  | "xml_name"
  | "xml_processing_instruction"
  | "xml_string"
  | "xml_text"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `_definition`: `class_definition`, `enum_definition`, `export_declaration`, `extension_definition`, `function_declaration`, `function_definition`, … */
  export type Definition =
    | "class_definition"
    | "enum_definition"
    | "export_declaration"
    | "extension_definition"
    | "function_declaration"
    | "function_definition"
    | "given_definition"
    | "import_declaration"
    | "object_definition"
    | "package_clause"
    | "package_object"
    | "trait_definition"
    | "type_definition"
    | "val_declaration"
    | "val_definition"
    | "var_declaration"
    | "var_definition";
  /** `_pattern`: `alternative_pattern`, `boolean_literal`, `capture_pattern`, `case_class_pattern`, `character_literal`, `floating_point_literal`, … */
  export type Pattern =
    | "alternative_pattern"
    | "boolean_literal"
    | "capture_pattern"
    | "case_class_pattern"
    | "character_literal"
    | "floating_point_literal"
    | "given_pattern"
    | "identifier"
    | "infix_pattern"
    | "integer_literal"
    | "interpolated_string_expression"
    | "named_tuple_pattern"
    | "null_literal"
    | "operator_identifier"
    | "quote_expression"
    | "repeat_pattern"
    | "stable_identifier"
    | "string"
    | "tuple_pattern"
    | "typed_pattern"
    | "unit"
    | "wildcard"
    | "xml_pattern";
  /** `expression`: `ascription_expression`, `assignment_expression`, `block`, `boolean_literal`, `call_expression`, `case_block`, … */
  export type Expression =
    | "ascription_expression"
    | "assignment_expression"
    | "block"
    | "boolean_literal"
    | "call_expression"
    | "case_block"
    | "character_literal"
    | "field_expression"
    | "floating_point_literal"
    | "for_expression"
    | "generic_function"
    | "identifier"
    | "if_expression"
    | "infix_expression"
    | "instance_expression"
    | "integer_literal"
    | "interpolated_string_expression"
    | "lambda_expression"
    | "macro_body"
    | "match_expression"
    | "method_value"
    | "null_literal"
    | "operator_identifier"
    | "parenthesized_expression"
    | "postfix_expression"
    | "prefix_expression"
    | "quote_expression"
    | "return_expression"
    | "splice_expression"
    | "string"
    | "throw_expression"
    | "try_expression"
    | "tuple_expression"
    | "unit"
    | "while_expression"
    | "wildcard"
    | "xml_expression";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.accessModifier()`: a `access_modifier`.
   *
   * ```text
   * (private | protected) [access_qualifier]
   * ```
   */
  export interface AccessModifier {
    /** The children, in order. Each is `access_qualifier` */
    children?: Child<"access_qualifier">[];
    /** Prints the `private` keyword. */
    private?: boolean;
    /** Prints the `protected` keyword. */
    protected?: boolean;
  }
  /**
   * The input of `b.accessQualifier()`: a `access_qualifier`.
   *
   * ```text
   * [ (identifier | operator_identifier) ]
   * ```
   */
  export interface AccessQualifier {
    /** The children, in order. Each is one of `identifier`, `operator_identifier` */
    children: (Child<"identifier" | "operator_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.alternativePattern()`: a `alternative_pattern`.
   *
   * ```text
   * |
   * ```
   */
  export interface AlternativePattern {
    /** The children, in order. Each is `_pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.annotatedType()`: a `annotated_type`.
   *
   * ```text
   * ((generic_type | projected_type | tuple_type | named_tuple_type | singleton_type | stable_type_identifier | type_identifier | applied_const…
   * ```
   */
  export interface AnnotatedType {
    /** The children, in order. Each is one of `annotation`, `applied_constructor_type`, `generic_type`, `literal_type`, `named_tuple_type`, `projected_type`, … */
    children: (
      | Child<
          | "annotation"
          | "applied_constructor_type"
          | "generic_type"
          | "literal_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.annotation()`: a `annotation`.
   *
   * ```text
   * @ ‹name› ‹arguments›
   * ```
   */
  export interface Annotation {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Many<Child<"arguments">>;
    /** One of `applied_constructor_type`, `generic_type`, `named_tuple_type`, `projected_type`, `singleton_type`, `stable_type_identifier`, … */
    name:
      | Child<
          | "applied_constructor_type"
          | "generic_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.appliedConstructorType()`: a `applied_constructor_type`.
   *
   * ```text
   * (generic_type | projected_type | stable_type_identifier | type_identifier) arguments
   * ```
   */
  export interface AppliedConstructorType {
    /** The children, in order. Each is one of `arguments`, `generic_type`, `projected_type`, `stable_type_identifier`, `type_identifier` */
    children?: (
      | Child<
          | "arguments"
          | "generic_type"
          | "projected_type"
          | "stable_type_identifier"
          | "type_identifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.arguments()`: a `arguments`.
   *
   * ```text
   * ( ([(expression | vararg | capture_pattern) [, (expression | vararg | capture_pattern)…] [,]] | using expression [, expression…] [,]) )
   * ```
   */
  export interface Arguments {
    /** The children, in order. Each is one of `capture_pattern`, `expression`, `vararg` */
    children?: (Child<"capture_pattern" | Kind.Expression | "vararg"> | Leaf | string)[];
    /** Prints the `using` keyword. */
    using?: boolean;
  }
  /**
   * The input of `b.arrowRenamedIdentifier()`: a `arrow_renamed_identifier`.
   *
   * ```text
   * ‹name› => ‹alias›
   * ```
   */
  export interface ArrowRenamedIdentifier {
    /** One of `identifier`, `operator_identifier`, `wildcard` */
    alias: Child<"identifier" | "operator_identifier" | "wildcard"> | Leaf | string;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.asRenamedIdentifier()`: a `as_renamed_identifier`.
   *
   * ```text
   * ‹name› as ‹alias›
   * ```
   */
  export interface AsRenamedIdentifier {
    /** One of `identifier`, `operator_identifier`, `wildcard` */
    alias: Child<"identifier" | "operator_identifier" | "wildcard"> | Leaf | string;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.ascriptionExpression()`: a `ascription_expression`.
   *
   * ```text
   * ((postfix_expression | (infix_expression | prefix_expression | (identifier | operator_identifier | literal | interpolated_string_expression…
   * ```
   */
  export interface AscriptionExpression {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    returnType?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "lazy_parameter_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "repeated_parameter_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "lazy_parameter_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "repeated_parameter_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is one of `annotation`, `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, … */
    children?: (
      | Child<
          | "annotation"
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "infix_expression"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "postfix_expression"
          | "prefix_expression"
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.assignmentExpression()`: a `assignment_expression`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   */
  export interface AssignmentExpression {
    /** One of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, …. Leave it out for an empty `block`. */
    left?:
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "postfix_expression"
          | "prefix_expression"
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string;
    /** One of `do_while_expression`, `expression`, `indented_block` */
    right: Child<"do_while_expression" | Kind.Expression | "indented_block"> | Leaf | string;
  }
  /**
   * The input of `b.binding()`: a `binding`.
   *
   * ```text
   * [erased_modifier] (‹name› | wildcard) [: ‹type›]
   * ```
   */
  export interface Binding {
    /** One of `identifier`, `operator_identifier` */
    name?: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "lazy_parameter_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "repeated_parameter_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is one of `erased_modifier`, `wildcard` */
    children?: (Child<"erased_modifier" | "wildcard"> | Leaf | string)[];
  }
  /**
   * The input of `b.bindings()`: a `bindings`.
   *
   * ```text
   * ( [binding [, binding…] [,]] )
   * ```
   */
  export interface Bindings {
    /** The children, in order. Each is `binding` */
    children?: Child<"binding">[];
  }
  /**
   * The input of `b.block()`: a `block`.
   *
   * ```text
   * { [(;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expression) [; […
   * ```
   */
  export interface Block {
    /** The children, in order. Each is one of `_definition`, `do_while_expression`, `expression` */
    children?: (Child<Kind.Definition | "do_while_expression" | Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.callExpression()`: a `call_expression`.
   *
   * ```text
   * (‹function› ‹arguments› | ‹function› : ‹arguments›)
   * ```
   */
  export interface CallExpression {
    /** One of `arguments`, `block`, `case_block`, `colon_argument`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments" | "block" | "case_block" | "colon_argument">;
    /** One of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, …. Leave it out for an empty `block`. */
    function?:
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "infix_expression"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "postfix_expression"
          | "prefix_expression"
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.capturePattern()`: a `capture_pattern`.
   *
   * ```text
   * ‹name› @ ‹pattern›
   * ```
   */
  export interface CapturePattern {
    /** One of `identifier`, `operator_identifier`, `wildcard` */
    name: Child<"identifier" | "operator_identifier" | "wildcard"> | Leaf | string;
    /** `_pattern` */
    pattern: Child<Kind.Pattern> | Leaf | string;
  }
  /**
   * The input of `b.captureRef()`: a `capture_ref`.
   *
   * ```text
   * ((identifier | operator_identifier) | stable_identifier | cap) [*] [. ((only | except) ‹typeArguments› | rd)…]
   * ```
   */
  export interface CaptureRef {
    /** `type_arguments` */
    typeArguments?: Many<Child<"type_arguments">>;
    /** The children, in order. Each is one of `identifier`, `operator_identifier`, `stable_identifier` */
    children?: (
      | Child<"identifier" | "operator_identifier" | "stable_identifier">
      | Leaf
      | string
    )[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
    /** Prints the `cap` keyword. */
    cap?: boolean;
    /** Prints the `except` keyword. */
    except?: boolean;
    /** Prints the `only` keyword. */
    only?: boolean;
    /** Prints the `rd` keyword. */
    rd?: boolean;
  }
  /**
   * The input of `b.captureSet()`: a `capture_set`.
   *
   * ```text
   * { [capture_ref [, capture_ref…]] }
   * ```
   */
  export interface CaptureSet {
    /** The children, in order. Each is `capture_ref` */
    children?: Child<"capture_ref">[];
  }
  /**
   * The input of `b.capturingType()`: a `capturing_type`.
   *
   * ```text
   * (‹base› ^ ‹captureSet› | ‹base› ^)
   * ```
   */
  export interface CapturingType {
    /** One of `annotated_type`, `applied_constructor_type`, `compound_type`, `generic_type`, `named_tuple_type`, `projected_type`, … */
    base:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "compound_type"
          | "generic_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string;
    /** `capture_set`. Leave it out for an empty `capture_set`. */
    captureSet?: Child<"capture_set">;
  }
  /**
   * The input of `b.caseBlock()`: a `case_block`.
   *
   * ```text
   * ({ } | { case_clause… })
   * ```
   */
  export interface CaseBlock {
    /** The children, in order. Each is `case_clause` */
    children?: Child<"case_clause">[];
  }
  /**
   * The input of `b.caseClassPattern()`: a `case_class_pattern`.
   *
   * ```text
   * ‹type› [‹typeArguments›] ( [‹pattern›] )
   * ```
   */
  export interface CaseClassPattern {
    /** One of `_pattern`, `named_pattern`, or `,` */
    pattern?: Many<Child<Kind.Pattern | "named_pattern"> | Leaf | string | ",">;
    /** One of `stable_type_identifier`, `type_identifier` */
    type: Child<"stable_type_identifier" | "type_identifier"> | Leaf | string;
    /** `type_arguments` */
    typeArguments?: Child<"type_arguments">;
  }
  /**
   * The input of `b.caseClause()`: a `case_clause`.
   *
   * ```text
   * case ‹pattern› [guard] => [‹body›]
   * ```
   */
  export interface CaseClause {
    /** One of `_definition`, `do_while_expression`, `expression`, or `;` */
    body?: Many<
      Child<Kind.Definition | "do_while_expression" | Kind.Expression> | Leaf | string | ";"
    >;
    /** `_pattern` */
    pattern: Child<Kind.Pattern> | Leaf | string;
    /** The children, in order. Each is `guard` */
    children?: Child<"guard">[];
  }
  /**
   * The input of `b.catchClause()`: a `catch_clause`.
   *
   * ```text
   * catch ((indented_block | indented_cases | (expression | do_while_expression)) | case ‹pattern› [guard] => ‹body›)
   * ```
   */
  export interface CatchClause {
    /** One of `expression`, `indented_block` */
    body?: Child<Kind.Expression | "indented_block"> | Leaf | string;
    /** `_pattern` */
    pattern?: Child<Kind.Pattern> | Leaf | string;
    /** The children, in order. Each is one of `do_while_expression`, `expression`, `guard`, `indented_block`, `indented_cases` */
    children?: (
      | Child<
          "do_while_expression" | Kind.Expression | "guard" | "indented_block" | "indented_cases"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.classDefinition()`: a `class_definition`.
   *
   * ```text
   * [annotation…] [modifiers] [case] class ‹name› [‹typeParameters›] [annotation…] [access_modifier] ‹classParameters› [‹extend›] [‹derive›] [‹…
   * ```
   */
  export interface ClassDefinition {
    /** `template_body` */
    body?: Many<Child<"template_body">>;
    /** `class_parameters` */
    classParameters?: Many<Child<"class_parameters">>;
    /** One of `derives_clause`, `uses_clause` */
    derive?: Child<"derives_clause" | "uses_clause">;
    /** `extends_clause` */
    extend?: Child<"extends_clause">;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `access_modifier`, `annotation`, `end_marker`, `modifiers` */
    children?: (
      | Child<"access_modifier" | "annotation" | "end_marker" | "modifiers">
      | Leaf
      | string
    )[];
    /** Prints the `case` keyword. */
    case?: boolean;
  }
  /**
   * The input of `b.classParameter()`: a `class_parameter`.
   *
   * ```text
   * [annotation…] [modifiers] [val | var] ‹name› [: ‹type›] [= ‹defaultValue›]
   * ```
   */
  export interface ClassParameter {
    /** `expression` */
    defaultValue?: Child<Kind.Expression> | Leaf | string;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "lazy_parameter_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "repeated_parameter_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is one of `annotation`, `modifiers` */
    children?: Child<"annotation" | "modifiers">[];
    /** Prints the `val` keyword. */
    val?: boolean;
    /** Prints the `var` keyword. */
    var?: boolean;
  }
  /**
   * The input of `b.classParameters()`: a `class_parameters`.
   *
   * ```text
   * ( (using (class_parameter [, class_parameter…] [,] | [erased_modifier] (lazy_parameter_type | (‹type› | repeated_parameter_type)) [, (lazy_…
   * ```
   */
  export interface ClassParameters {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is one of `class_parameter`, `erased_modifier`, `lazy_parameter_type`, `repeated_parameter_type` */
    children?: (
      | Child<
          "class_parameter" | "erased_modifier" | "lazy_parameter_type" | "repeated_parameter_type"
        >
      | Leaf
      | string
    )[];
    /** Prints the `implicit` keyword. */
    implicit?: boolean;
    /** Prints the `using` keyword. */
    using?: boolean;
  }
  /**
   * The input of `b.colonArgument()`: a `colon_argument`.
   *
   * ```text
   * [‹lambdaStart›] (indented_block | indented_cases)
   * ```
   */
  export interface ColonArgument {
    /** One of `bindings`, `identifier`, `operator_identifier`, `wildcard`, or `=>`, `?=>`. Leave it out for an empty `bindings`. */
    lambdaStart?: Many<
      | Child<"bindings" | "identifier" | "operator_identifier" | "wildcard">
      | Leaf
      | string
      | "=>"
      | "?=>"
    >;
    /** The children, in order. Each is one of `indented_block`, `indented_cases` */
    children: Child<"indented_block" | "indented_cases">[];
  }
  /**
   * The input of `b.comment()`: a `comment`.
   *
   * ```text
   * // (using_directive | ‹text›)
   * ```
   */
  export interface Comment {
    /** The children, in order. Each is `using_directive` */
    children?: Child<"using_directive">[];
  }
  /**
   * The input of `b.compilationUnit()`: a `compilation_unit`.
   *
   * ```text
   * [comment] [(expression | do_while_expression) [; (expression | do_while_expression)…] [;]]
   * ```
   */
  export interface CompilationUnit {
    /** The children, in order. Each is one of `_definition`, `comment`, `do_while_expression`, `expression` */
    children?: (
      | Child<Kind.Definition | "comment" | "do_while_expression" | Kind.Expression>
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.compoundType()`: a `compound_type`.
   *
   * ```text
   * (‹base› with ‹extra›… | ‹base› refinement | ‹base› with ‹extra›… refinement)
   * ```
   */
  export interface CompoundType {
    /** One of `annotated_type`, `applied_constructor_type`, `compound_type`, `generic_type`, `named_tuple_type`, `projected_type`, … */
    base:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "compound_type"
          | "generic_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string;
    /** One of `annotated_type`, `applied_constructor_type`, `generic_type`, `named_tuple_type`, `projected_type`, `singleton_type`, … */
    extra?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "generic_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is `refinement` */
    children?: Child<"refinement">[];
  }
  /**
   * The input of `b.contextBound()`: a `context_bound`.
   *
   * ```text
   * ‹type› [as ‹name›]
   * ```
   */
  export interface ContextBound {
    /** One of `identifier`, `operator_identifier` */
    name?: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.contravariantTypeParameter()`: a `contravariant_type_parameter`.
   *
   * ```text
   * - ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›] [‹bound›] [‹bound›]
   * ```
   */
  export interface ContravariantTypeParameter {
    /** One of `context_bound`, `lower_bound`, `upper_bound`, `view_bound`, or `,`, `:`, `{`, `}` */
    bound?: Many<
      Child<"context_bound" | "lower_bound" | "upper_bound" | "view_bound"> | "," | ":" | "{" | "}"
    >;
    /** One of `identifier`, `operator_identifier`, `wildcard` */
    name: Child<"identifier" | "operator_identifier" | "wildcard"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `capture_variable` */
    children?: (Child<"capture_variable"> | Leaf | string)[];
  }
  /**
   * The input of `b.covariantTypeParameter()`: a `covariant_type_parameter`.
   *
   * ```text
   * + ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›] [‹bound›] [‹bound›]
   * ```
   */
  export interface CovariantTypeParameter {
    /** One of `context_bound`, `lower_bound`, `upper_bound`, `view_bound`, or `,`, `:`, `{`, `}` */
    bound?: Many<
      Child<"context_bound" | "lower_bound" | "upper_bound" | "view_bound"> | "," | ":" | "{" | "}"
    >;
    /** One of `identifier`, `operator_identifier`, `wildcard` */
    name: Child<"identifier" | "operator_identifier" | "wildcard"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `capture_variable` */
    children?: (Child<"capture_variable"> | Leaf | string)[];
  }
  /**
   * The input of `b.derivesClause()`: a `derives_clause`.
   *
   * ```text
   * derives ‹type› [, ‹type›…]
   * ```
   */
  export interface DerivesClause {
    /** One of `stable_type_identifier`, `type_identifier` */
    type: Many<Child<"stable_type_identifier" | "type_identifier"> | Leaf | string>;
  }
  /**
   * The input of `b.doWhileExpression()`: a `do_while_expression`.
   *
   * ```text
   * do ‹body› while ‹condition›
   * ```
   */
  export interface DoWhileExpression {
    /** `expression` */
    body: Child<Kind.Expression> | Leaf | string;
    /** One of `block`, `parenthesized_expression`, `expression`. Leave it out for an empty `block`. */
    condition?: Child<"block" | "parenthesized_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.earlyDefs()`: a `early_defs`.
   *
   * ```text
   * { [([self_type] (;… [(expression | do_while_expression) [[;…] (expression | do_while_expression)…] [[;…]]] | (expression | do_while_express…
   * ```
   */
  export interface EarlyDefs {
    /** The children, in order. Each is one of `_definition`, `do_while_expression`, `expression`, `self_type` */
    children?: (
      | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.enumBody()`: a `enum_body`.
   *
   * ```text
   * (: [self_type] (enum_case_definitions | expression) [; (enum_case_definitions | expression)…] [;] | { [self_type] [(enum_case_definitions |…
   * ```
   */
  export interface EnumBody {
    /** The children, in order. Each is one of `_definition`, `enum_case_definitions`, `expression`, `self_type` */
    children?: (
      | Child<Kind.Definition | "enum_case_definitions" | Kind.Expression | "self_type">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.enumCaseDefinitions()`: a `enum_case_definitions`.
   *
   * ```text
   * [annotation…] [modifiers] case (simple_enum_case [, simple_enum_case…] | full_enum_case)
   * ```
   */
  export interface EnumCaseDefinitions {
    /** The children, in order. Each is one of `annotation`, `full_enum_case`, `modifiers`, `simple_enum_case` */
    children: Child<"annotation" | "full_enum_case" | "modifiers" | "simple_enum_case">[];
  }
  /**
   * The input of `b.enumDefinition()`: a `enum_definition`.
   *
   * ```text
   * [annotation…] [modifiers] enum ‹name› [‹typeParameters›] [annotation…] [access_modifier] ‹classParameters› [‹extend›] [‹derive›] ‹body› [en…
   * ```
   */
  export interface EnumDefinition {
    /** `enum_body` */
    body: Child<"enum_body">;
    /** `class_parameters` */
    classParameters?: Many<Child<"class_parameters">>;
    /** One of `derives_clause`, `uses_clause` */
    derive?: Child<"derives_clause" | "uses_clause">;
    /** `extends_clause` */
    extend?: Child<"extends_clause">;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `access_modifier`, `annotation`, `end_marker`, `modifiers` */
    children?: (
      | Child<"access_modifier" | "annotation" | "end_marker" | "modifiers">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.enumerator()`: a `enumerator`.
   *
   * ```text
   * ([case] (<- | ← | =) (expression | indented_block) [guard] | guard…)
   * ```
   */
  export interface Enumerator {
    /** The children, in order. Each is one of `_pattern`, `expression`, `guard`, `indented_block` */
    children: (
      | Child<Kind.Pattern | Kind.Expression | "guard" | "indented_block">
      | Leaf
      | string
    )[];
    /** Prints the `case` keyword. */
    case?: boolean;
  }
  /**
   * The input of `b.enumerators()`: a `enumerators`.
   *
   * ```text
   * enumerator [; enumerator…]
   * ```
   */
  export interface Enumerators {
    /** The children, in order. Each is `enumerator` */
    children: Child<"enumerator">[];
  }
  /**
   * The input of `b.existentialType()`: a `existential_type`.
   *
   * ```text
   * ‹type› forSome refinement
   * ```
   */
  export interface ExistentialType {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `generic_type`, `infix_type`, … */
    type:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string;
    /** The children, in order. Each is `refinement` */
    children: Child<"refinement">[];
  }
  /**
   * The input of `b.exportDeclaration()`: a `export_declaration`.
   *
   * ```text
   * export (‹path› [. (given (function_type | compound_type | capturing_type | infix_type | match_type | annotated_type | literal_type | struct…
   * ```
   */
  export interface ExportDeclaration {
    /** One of `identifier`, `operator_identifier`, or `.` */
    path?: Many<Child<"identifier" | "operator_identifier"> | Leaf | string | ".">;
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `as_renamed_identifier`, `capturing_type`, `compound_type`, `existential_type`, … */
    children?: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "as_renamed_identifier"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "namespace_selectors"
          | "namespace_wildcard"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
    /** Prints the `given` keyword. */
    given?: boolean;
  }
  /**
   * The input of `b.extendsClause()`: a `extends_clause`.
   *
   * ```text
   * extends ‹type›
   * ```
   */
  export interface ExtendsClause {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Many<Child<"arguments">>;
    /** One of `annotated_type`, `applied_constructor_type`, `arguments`, `compound_type`, `generic_type`, `named_tuple_type`, …, or `,`, `with`. Leave it out for an empty `arguments`. */
    type?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "arguments"
          | "compound_type"
          | "generic_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string
      | ","
      | "with"
    >;
  }
  /**
   * The input of `b.extensionDefinition()`: a `extension_definition`.
   *
   * ```text
   * extension [‹typeParameters›] ‹parameters› ‹body› [end_marker]
   * ```
   */
  export interface ExtensionDefinition {
    /** One of `_definition`, `do_while_expression`, `expression`, or `;`, `{`, `}` */
    body: Many<
      | Child<Kind.Definition | "do_while_expression" | Kind.Expression>
      | Leaf
      | string
      | ";"
      | "{"
      | "}"
    >;
    /** `parameters` */
    parameters?: Many<Child<"parameters">>;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `end_marker` */
    children?: (Child<"end_marker"> | Leaf | string)[];
  }
  /**
   * The input of `b.fieldExpression()`: a `field_expression`.
   *
   * ```text
   * ‹value› . ‹field›
   * ```
   */
  export interface FieldExpression {
    /** One of `identifier`, `operator_identifier` */
    field: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, …. Leave it out for an empty `block`. */
    value?:
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.finallyClause()`: a `finally_clause`.
   *
   * ```text
   * finally (indented_block | indented_cases | (expression | do_while_expression))
   * ```
   */
  export interface FinallyClause {
    /** The children, in order. Each is one of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    children: (
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.forExpression()`: a `for_expression`.
   *
   * ```text
   * (for ‹enumerators› (‹body› | do ‹body› | yield ‹body›) | for ‹enumerators› (do ‹body› | yield ‹body›) [end_marker])
   * ```
   */
  export interface ForExpression {
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    body:
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string;
    /** `enumerators`, or `(`, `)`, `{`, `}` */
    enumerators: Many<Child<"enumerators"> | "(" | ")" | "{" | "}">;
    /** The children, in order. Each is `end_marker` */
    children?: (Child<"end_marker"> | Leaf | string)[];
    /** Prints the `do` keyword. */
    do?: boolean;
    /** Prints the `for` keyword. */
    for?: boolean;
    /** Prints the `yield` keyword. */
    yield?: boolean;
  }
  /**
   * The input of `b.fullEnumCase()`: a `full_enum_case`.
   *
   * ```text
   * ‹name› [‹typeParameters›] ‹classParameters› [‹extend›]
   * ```
   */
  export interface FullEnumCase {
    /** `class_parameters` */
    classParameters: Many<Child<"class_parameters">>;
    /** `extends_clause` */
    extend?: Child<"extends_clause">;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
  }
  /**
   * The input of `b.functionDeclaration()`: a `function_declaration`.
   *
   * ```text
   * [annotation…] [modifiers] def ‹name› ‹parameters› [: ‹returnType›]
   * ```
   */
  export interface FunctionDeclaration {
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `parameters`, `type_parameters` */
    parameters?: Many<Child<"parameters" | "type_parameters">>;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    returnType?:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** The children, in order. Each is one of `annotation`, `modifiers` */
    children?: Child<"annotation" | "modifiers">[];
  }
  /**
   * The input of `b.functionDefinition()`: a `function_definition`.
   *
   * ```text
   * [annotation…] [modifiers] def ‹name› ‹parameters› [: ‹returnType›] (= ‹body› | ‹body›) [end_marker]
   * ```
   */
  export interface FunctionDefinition {
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    body:
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `parameters`, `type_parameters` */
    parameters?: Many<Child<"parameters" | "type_parameters">>;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    returnType?:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** The children, in order. Each is one of `annotation`, `end_marker`, `modifiers` */
    children?: (Child<"annotation" | "end_marker" | "modifiers"> | Leaf | string)[];
  }
  /**
   * The input of `b.functionType()`: a `function_type`.
   *
   * ```text
   * (‹typeParameters› (=> | ?=> | (-> | ?->)) [‹captureSet›] ‹returnType› | ‹parameterTypes› (=> | ?=> | (-> | ?->)) [‹captureSet›] ‹returnType…
   * ```
   */
  export interface FunctionType {
    /** `capture_set`. Leave it out for an empty `capture_set`. */
    captureSet?: Child<"capture_set">;
    /** `parameter_types` */
    parameterTypes?: Child<"parameter_types">;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    returnType:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
  }
  /**
   * The input of `b.genericFunction()`: a `generic_function`.
   *
   * ```text
   * ‹function› ‹typeArguments›
   * ```
   */
  export interface GenericFunction {
    /** `expression` */
    function: Child<Kind.Expression> | Leaf | string;
    /** `type_arguments` */
    typeArguments: Child<"type_arguments">;
  }
  /**
   * The input of `b.genericType()`: a `generic_type`.
   *
   * ```text
   * ‹type› ‹typeArguments›
   * ```
   */
  export interface GenericType {
    /** One of `applied_constructor_type`, `generic_type`, `named_tuple_type`, `projected_type`, `singleton_type`, `stable_type_identifier`, … */
    type:
      | Child<
          | "applied_constructor_type"
          | "generic_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string;
    /** `type_arguments` */
    typeArguments: Child<"type_arguments">;
  }
  /**
   * The input of `b.givenConditional()`: a `given_conditional`.
   *
   * ```text
   * parameters
   * ```
   */
  export interface GivenConditional {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is one of `erased_modifier`, `lazy_parameter_type`, `parameter`, `repeated_parameter_type` */
    children?: (
      | Child<"erased_modifier" | "lazy_parameter_type" | "parameter" | "repeated_parameter_type">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.givenDefinition()`: a `given_definition`.
   *
   * ```text
   * [annotation…] [modifiers] given [[‹name›] [‹typeParameters›] ‹parameters› :] [(given_conditional | type_parameters) =>…] (‹returnType› | ‹r…
   * ```
   */
  export interface GivenDefinition {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Many<Child<"arguments">>;
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases`, `template_body`, `with_template_body` */
    body?:
      | Child<
          | "do_while_expression"
          | Kind.Expression
          | "indented_block"
          | "indented_cases"
          | "template_body"
          | "with_template_body"
        >
      | Leaf
      | string;
    /** One of `annotated_type`, `applied_constructor_type`, `arguments`, `compound_type`, `generic_type`, `named_tuple_type`, …. Leave it out for an empty `arguments`. */
    extra?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "arguments"
          | "compound_type"
          | "generic_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** One of `identifier`, `operator_identifier` */
    name?: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** `parameters` */
    parameters?: Many<Child<"parameters">>;
    /** One of `annotated_type`, `applied_constructor_type`, `arguments`, `compound_type`, `generic_type`, `infix_type`, …, or `,`, `:`, `with`. Leave it out for an empty `arguments`. */
    returnType?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "arguments"
          | "compound_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
          | "with_template_body"
        >
      | Leaf
      | string
      | ","
      | ":"
      | "with"
    >;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `annotation`, `end_marker`, `given_conditional`, `modifiers`, `type_parameters` */
    children?: (
      | Child<"annotation" | "end_marker" | "given_conditional" | "modifiers" | "type_parameters">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.givenPattern()`: a `given_pattern`.
   *
   * ```text
   * given ‹type›
   * ```
   */
  export interface GivenPattern {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.guard()`: a `guard`.
   *
   * ```text
   * if ‹condition›
   * ```
   */
  export interface Guard {
    /** One of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, …. Leave it out for an empty `block`. */
    condition?:
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "infix_expression"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "postfix_expression"
          | "prefix_expression"
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.identifiers()`: a `identifiers`.
   *
   * ```text
   * identifier , identifier [, identifier…]
   * ```
   */
  export interface Identifiers {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.ifExpression()`: a `if_expression`.
   *
   * ```text
   * [inline_modifier] if (‹condition› ‹consequence› [[;] else ‹alternative›] | ‹condition› ‹consequence› [[;] else ‹alternative›] [end_marker])
   * ```
   */
  export interface IfExpression {
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    alternative?:
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string;
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases`, or `then` */
    condition: Many<
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string
      | "then"
    >;
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    consequence:
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string;
    /** The children, in order. Each is one of `end_marker`, `inline_modifier` */
    children?: (Child<"end_marker" | "inline_modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.importDeclaration()`: a `import_declaration`.
   *
   * ```text
   * import (‹path› [. (given (function_type | compound_type | capturing_type | infix_type | match_type | annotated_type | literal_type | struct…
   * ```
   */
  export interface ImportDeclaration {
    /** One of `identifier`, `operator_identifier`, or `.` */
    path?: Many<Child<"identifier" | "operator_identifier"> | Leaf | string | ".">;
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `as_renamed_identifier`, `capturing_type`, `compound_type`, `existential_type`, … */
    children?: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "as_renamed_identifier"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "namespace_selectors"
          | "namespace_wildcard"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
    /** Prints the `given` keyword. */
    given?: boolean;
  }
  /**
   * The input of `b.indentedBlock()`: a `indented_block`.
   *
   * ```text
   * ((;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expression) [; [;……
   * ```
   */
  export interface IndentedBlock {
    /** The children, in order. Each is one of `_definition`, `do_while_expression`, `expression` */
    children?: (Child<Kind.Definition | "do_while_expression" | Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.indentedCases()`: a `indented_cases`.
   *
   * ```text
   * case_clause…
   * ```
   */
  export interface IndentedCases {
    /** The children, in order. Each is `case_clause` */
    children: Child<"case_clause">[];
  }
  /**
   * The input of `b.infixExpression()`: a `infix_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface InfixExpression {
    /** One of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, …. Leave it out for an empty `block`. */
    left?:
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "infix_expression"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "prefix_expression"
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string;
    /** One of `identifier`, `operator_identifier` */
    operator: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, …. Leave it out for an empty `block`. */
    right?:
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "infix_expression"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "prefix_expression"
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.infixPattern()`: a `infix_pattern`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface InfixPattern {
    /** One of `boolean_literal`, `capture_pattern`, `case_class_pattern`, `character_literal`, `floating_point_literal`, `given_pattern`, … */
    left:
      | Child<
          | "boolean_literal"
          | "capture_pattern"
          | "case_class_pattern"
          | "character_literal"
          | "floating_point_literal"
          | "given_pattern"
          | "identifier"
          | "infix_pattern"
          | "integer_literal"
          | "interpolated_string_expression"
          | "named_tuple_pattern"
          | "null_literal"
          | "operator_identifier"
          | "quote_expression"
          | "stable_identifier"
          | "string"
          | "tuple_pattern"
          | "unit"
          | "wildcard"
          | "xml_pattern"
        >
      | Leaf
      | string;
    /** One of `identifier`, `operator_identifier` */
    operator: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `boolean_literal`, `capture_pattern`, `case_class_pattern`, `character_literal`, `floating_point_literal`, `given_pattern`, … */
    right:
      | Child<
          | "boolean_literal"
          | "capture_pattern"
          | "case_class_pattern"
          | "character_literal"
          | "floating_point_literal"
          | "given_pattern"
          | "identifier"
          | "infix_pattern"
          | "integer_literal"
          | "interpolated_string_expression"
          | "named_tuple_pattern"
          | "null_literal"
          | "operator_identifier"
          | "quote_expression"
          | "stable_identifier"
          | "string"
          | "tuple_pattern"
          | "unit"
          | "wildcard"
          | "xml_pattern"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.infixType()`: a `infix_type`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface InfixType {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `generic_type`, `infix_type`, … */
    left:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string;
    /** One of `identifier`, `operator_identifier` */
    operator: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `generic_type`, `infix_type`, … */
    right:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.instanceExpression()`: a `instance_expression`.
   *
   * ```text
   * (new ((annotated_type | (generic_type | projected_type | tuple_type | named_tuple_type | singleton_type | stable_type_identifier | type_ide…
   * ```
   */
  export interface InstanceExpression {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Many<Child<"arguments">>;
    /** `early_defs`. Leave it out for an empty `early_defs`. */
    earlyDefs?: Child<"early_defs">;
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `compound_type`, `end_marker`, `generic_type`, `named_tuple_type`, … */
    children: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "compound_type"
          | "end_marker"
          | "generic_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "template_body"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
    /** Prints the `new` keyword. */
    new?: boolean;
  }
  /**
   * The input of `b.interpolatedString()`: a `interpolated_string`.
   *
   * ```text
   * (" [(escape_sequence | interpolation)…] | """ [(escape_sequence | interpolation)…])
   * ```
   */
  export interface InterpolatedString {
    /** The children, in order. Each is one of `escape_sequence`, `interpolation` */
    children?: (Child<"escape_sequence" | "interpolation"> | Leaf | string)[];
  }
  /**
   * The input of `b.interpolatedStringExpression()`: a `interpolated_string_expression`.
   *
   * ```text
   * ‹interpolator› interpolated_string
   * ```
   */
  export interface InterpolatedStringExpression {
    /** `identifier` */
    interpolator: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `interpolated_string` */
    children: Child<"interpolated_string">[];
  }
  /**
   * The input of `b.interpolation()`: a `interpolation`.
   *
   * ```text
   * $ (identifier | block | { capture_pattern })
   * ```
   */
  export interface Interpolation {
    /** The children, in order. Each is one of `block`, `capture_pattern`, `identifier` */
    children?: (Child<"block" | "capture_pattern" | "identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.lambdaExpression()`: a `lambda_expression`.
   *
   * ```text
   * ([‹typeParameters› =>] ‹parameters› (=> | ?=>) (indented_block | indented_cases | (expression | do_while_expression)) | ‹typeParameters› =>…
   * ```
   */
  export interface LambdaExpression {
    /** One of `annotated_type`, `applied_constructor_type`, `bindings`, `capturing_type`, `compound_type`, `existential_type`, …, or `:`, `implicit`. Leave it out for an empty `bindings`. */
    parameters?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "bindings"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "identifier"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "operator_identifier"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
      | ":"
      | "implicit"
    >;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `_definition`, `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    children?: (
      | Child<
          | Kind.Definition
          | "do_while_expression"
          | Kind.Expression
          | "indented_block"
          | "indented_cases"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.lazyParameterType()`: a `lazy_parameter_type`.
   *
   * ```text
   * (=> | (-> | ?->)) [‹captureSet›] ‹type›
   * ```
   */
  export interface LazyParameterType {
    /** `capture_set`. Leave it out for an empty `capture_set`. */
    captureSet?: Child<"capture_set">;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "repeated_parameter_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
  }
  /**
   * The input of `b.literalType()`: a `literal_type`.
   *
   * ```text
   * (integer_literal | floating_point_literal | boolean_literal | character_literal | string)
   * ```
   */
  export interface LiteralType {
    /** The children, in order. Each is one of `boolean_literal`, `character_literal`, `floating_point_literal`, `integer_literal`, `string` */
    children: (
      | Child<
          | "boolean_literal"
          | "character_literal"
          | "floating_point_literal"
          | "integer_literal"
          | "string"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.lowerBound()`: a `lower_bound`.
   *
   * ```text
   * >: ‹type›
   * ```
   */
  export interface LowerBound {
    /** One of `annotated_type`, `applied_constructor_type`, `capture_set`, `capturing_type`, `compound_type`, `existential_type`, …. Leave it out for an empty `capture_set`. */
    type?:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capture_set"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.macroBody()`: a `macro_body`.
   *
   * ```text
   * macro (infix_expression | prefix_expression | (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_e…
   * ```
   */
  export interface MacroBody {
    /** The children, in order. Each is one of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, … */
    children?: (
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "infix_expression"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "prefix_expression"
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.matchExpression()`: a `match_expression`.
   *
   * ```text
   * ([inline_modifier] ‹value› match (‹body› | ‹body› [end_marker]) | ‹value› . match ‹body› [end_marker])
   * ```
   */
  export interface MatchExpression {
    /** One of `case_block`, `indented_cases` */
    body: Child<"case_block" | "indented_cases">;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `end_marker`, `inline_modifier` */
    children?: (Child<"end_marker" | "inline_modifier"> | Leaf | string)[];
    /** Prints the `match` keyword. */
    match?: boolean;
  }
  /**
   * The input of `b.matchType()`: a `match_type`.
   *
   * ```text
   * (compound_type | capturing_type | infix_type | (annotated_type | (generic_type | projected_type | tuple_type | named_tuple_type | singleton…
   * ```
   */
  export interface MatchType {
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `generic_type`, `infix_type`, … */
    children: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_case_clause"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.methodValue()`: a `method_value`.
   *
   * ```text
   * (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_expression | wildcard | block | splice_expressi…
   * ```
   */
  export interface MethodValue {
    /** The children, in order. Each is one of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, … */
    children?: (
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.modifiers()`: a `modifiers`.
   *
   * ```text
   * (abstract | final | sealed | implicit | lazy | override | access_modifier | inline_modifier | erased_modifier | infix_modifier | into_modif…
   * ```
   */
  export interface Modifiers {
    /** The children, in order. Each is one of `access_modifier`, `consume_modifier`, `erased_modifier`, `infix_modifier`, `inline_modifier`, `into_modifier`, … */
    children?: (
      | Child<
          | "access_modifier"
          | "consume_modifier"
          | "erased_modifier"
          | "infix_modifier"
          | "inline_modifier"
          | "into_modifier"
          | "open_modifier"
          | "tracked_modifier"
          | "transparent_modifier"
          | "update_modifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `abstract` keyword. */
    abstract?: boolean;
    /** Prints the `final` keyword. */
    final?: boolean;
    /** Prints the `implicit` keyword. */
    implicit?: boolean;
    /** Prints the `lazy` keyword. */
    lazy?: boolean;
    /** Prints the `override` keyword. */
    override?: boolean;
    /** Prints the `sealed` keyword. */
    sealed?: boolean;
  }
  /**
   * The input of `b.nameAndType()`: a `name_and_type`.
   *
   * ```text
   * [erased_modifier] ‹name› : ‹type›
   * ```
   */
  export interface NameAndType {
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "lazy_parameter_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "repeated_parameter_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is `erased_modifier` */
    children?: (Child<"erased_modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.namedPattern()`: a `named_pattern`.
   *
   * ```text
   * (identifier | operator_identifier) =
   * ```
   */
  export interface NamedPattern {
    /** The children, in order. Each is `_pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.namedTuplePattern()`: a `named_tuple_pattern`.
   *
   * ```text
   * ( named_pattern [, named_pattern…] [,] )
   * ```
   */
  export interface NamedTuplePattern {
    /** The children, in order. Each is `named_pattern` */
    children: Child<"named_pattern">[];
  }
  /**
   * The input of `b.namedTupleType()`: a `named_tuple_type`.
   *
   * ```text
   * ( name_and_type [, name_and_type…] [,] )
   * ```
   */
  export interface NamedTupleType {
    /** The children, in order. Each is `name_and_type` */
    children: Child<"name_and_type">[];
  }
  /**
   * The input of `b.namedTypeArgument()`: a `named_type_argument`.
   *
   * ```text
   * ‹name› = ‹type›
   * ```
   */
  export interface NamedTypeArgument {
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.namespaceSelectors()`: a `namespace_selectors`.
   *
   * ```text
   * { (given (function_type | compound_type | capturing_type | infix_type | match_type | (annotated_type | (generic_type | projected_type | tup…
   * ```
   */
  export interface NamespaceSelectors {
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `arrow_renamed_identifier`, `as_renamed_identifier`, `capturing_type`, `compound_type`, … */
    children?: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "arrow_renamed_identifier"
          | "as_renamed_identifier"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "identifier"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "namespace_wildcard"
          | "operator_identifier"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
    /** Prints the `given` keyword. */
    given?: boolean;
  }
  /**
   * The input of `b.objectDefinition()`: a `object_definition`.
   *
   * ```text
   * [annotation…] [modifiers] [case] object ‹name› [‹extend›] [‹derive›] [‹body›] [end_marker]
   * ```
   */
  export interface ObjectDefinition {
    /** `template_body` */
    body?: Many<Child<"template_body">>;
    /** One of `derives_clause`, `uses_clause` */
    derive?: Child<"derives_clause" | "uses_clause">;
    /** `extends_clause` */
    extend?: Child<"extends_clause">;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `annotation`, `end_marker`, `modifiers` */
    children?: (Child<"annotation" | "end_marker" | "modifiers"> | Leaf | string)[];
    /** Prints the `case` keyword. */
    case?: boolean;
  }
  /**
   * The input of `b.packageClause()`: a `package_clause`.
   *
   * ```text
   * package ‹name› [‹body›] [end_marker]
   * ```
   */
  export interface PackageClause {
    /** `template_body` */
    body?: Child<"template_body">;
    /** `package_identifier` */
    name: Child<"package_identifier">;
    /** The children, in order. Each is `end_marker` */
    children?: (Child<"end_marker"> | Leaf | string)[];
  }
  /**
   * The input of `b.packageIdentifier()`: a `package_identifier`.
   *
   * ```text
   * ((identifier | operator_identifier) | identifier) [. ((identifier | operator_identifier) | identifier)…]
   * ```
   */
  export interface PackageIdentifier {
    /** The children, in order. Each is one of `identifier`, `operator_identifier` */
    children: (Child<"identifier" | "operator_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.packageObject()`: a `package_object`.
   *
   * ```text
   * package object ‹name› [‹extend›] [‹derive›] [‹body›] [end_marker]
   * ```
   */
  export interface PackageObject {
    /** `template_body` */
    body?: Many<Child<"template_body">>;
    /** One of `derives_clause`, `uses_clause` */
    derive?: Child<"derives_clause" | "uses_clause">;
    /** `extends_clause` */
    extend?: Child<"extends_clause">;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** The children, in order. Each is `end_marker` */
    children?: (Child<"end_marker"> | Leaf | string)[];
  }
  /**
   * The input of `b.parameter()`: a `parameter`.
   *
   * ```text
   * [annotation…] [inline_modifier] [erased_modifier | consume_modifier] [tracked_modifier] [val | var] ‹name› : ‹type› [= ‹defaultValue›]
   * ```
   */
  export interface Parameter {
    /** `expression` */
    defaultValue?: Child<Kind.Expression> | Leaf | string;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "lazy_parameter_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "repeated_parameter_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is one of `annotation`, `consume_modifier`, `erased_modifier`, `inline_modifier`, `tracked_modifier` */
    children?: (
      | Child<
          | "annotation"
          | "consume_modifier"
          | "erased_modifier"
          | "inline_modifier"
          | "tracked_modifier"
        >
      | Leaf
      | string
    )[];
    /** Prints the `val` keyword. */
    val?: boolean;
    /** Prints the `var` keyword. */
    var?: boolean;
  }
  /**
   * The input of `b.parameterTypes()`: a `parameter_types`.
   *
   * ```text
   * ((annotated_type | (generic_type | projected_type | tuple_type | named_tuple_type | singleton_type | stable_type_identifier | type_identifi…
   * ```
   */
  export interface ParameterTypes {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `erased_modifier`, `generic_type`, … */
    children?: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "erased_modifier"
          | "generic_type"
          | "infix_type"
          | "lazy_parameter_type"
          | "named_tuple_type"
          | "projected_type"
          | "repeated_parameter_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.parameters()`: a `parameters`.
   *
   * ```text
   * (( [implicit] [parameter [, parameter…] [,]] ) | ( using (parameter [, parameter…] [,] | [erased_modifier] (lazy_parameter_type | (‹type› |…
   * ```
   */
  export interface Parameters {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    >;
    /** The children, in order. Each is one of `erased_modifier`, `lazy_parameter_type`, `parameter`, `repeated_parameter_type` */
    children?: (
      | Child<"erased_modifier" | "lazy_parameter_type" | "parameter" | "repeated_parameter_type">
      | Leaf
      | string
    )[];
    /** Prints the `implicit` keyword. */
    implicit?: boolean;
    /** Prints the `using` keyword. */
    using?: boolean;
  }
  /**
   * The input of `b.parenthesizedExpression()`: a `parenthesized_expression`.
   *
   * ```text
   * ( expression [,] )
   * ```
   */
  export interface ParenthesizedExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.postfixExpression()`: a `postfix_expression`.
   *
   * ```text
   * ((infix_expression | prefix_expression | (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_expres…
   * ```
   */
  export interface PostfixExpression {
    /** The children, in order. Each is one of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, … */
    children?: (
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "infix_expression"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "prefix_expression"
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.prefixExpression()`: a `prefix_expression`.
   *
   * ```text
   * (+ | - | ! | ~) (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_expression | wildcard | block |…
   * ```
   */
  export interface PrefixExpression {
    /** The children, in order. Each is one of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, … */
    children?: (
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string
    )[];
    /** Prints the `!` keyword. */
    "!"?: boolean;
  }
  /**
   * The input of `b.projectedType()`: a `projected_type`.
   *
   * ```text
   * ‹type› # ‹selector›
   * ```
   */
  export interface ProjectedType {
    /** `type_identifier` */
    selector: Child<"type_identifier"> | Leaf | string;
    /** One of `applied_constructor_type`, `generic_type`, `named_tuple_type`, `projected_type`, `singleton_type`, `stable_type_identifier`, … */
    type:
      | Child<
          | "applied_constructor_type"
          | "generic_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.quoteExpression()`: a `quote_expression`.
   *
   * ```text
   * ' ({ [;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expression) [;…
   * ```
   */
  export interface QuoteExpression {
    /** The children, in order. Each is one of `_definition`, `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `do_while_expression`, … */
    children?: (
      | Child<
          | Kind.Definition
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "do_while_expression"
          | "existential_type"
          | Kind.Expression
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.refinement()`: a `refinement`.
   *
   * ```text
   * template_body
   * ```
   */
  export interface Refinement {
    /** The children, in order. Each is one of `_definition`, `do_while_expression`, `expression`, `self_type` */
    children?: (
      | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.repeatPattern()`: a `repeat_pattern`.
   *
   * ```text
   * ‹pattern› *
   * ```
   */
  export interface RepeatPattern {
    /** `_pattern` */
    pattern: Child<Kind.Pattern> | Leaf | string;
  }
  /**
   * The input of `b.repeatedParameterType()`: a `repeated_parameter_type`.
   *
   * ```text
   * ‹type› *
   * ```
   */
  export interface RepeatedParameterType {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.returnExpression()`: a `return_expression`.
   *
   * ```text
   * return [expression | do_while_expression]
   * ```
   */
  export interface ReturnExpression {
    /** The children, in order. Each is one of `do_while_expression`, `expression` */
    children?: (Child<"do_while_expression" | Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.selfType()`: a `self_type`.
   *
   * ```text
   * (identifier | operator_identifier | wildcard) [: (function_type | compound_type | capturing_type | infix_type | match_type | (annotated_typ…
   * ```
   */
  export interface SelfType {
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    children: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "identifier"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "operator_identifier"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.simpleEnumCase()`: a `simple_enum_case`.
   *
   * ```text
   * ‹name› [‹extend›]
   * ```
   */
  export interface SimpleEnumCase {
    /** `extends_clause` */
    extend?: Child<"extends_clause">;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.singletonType()`: a `singleton_type`.
   *
   * ```text
   * ((identifier | operator_identifier) | stable_identifier) . type
   * ```
   */
  export interface SingletonType {
    /** The children, in order. Each is one of `identifier`, `operator_identifier`, `stable_identifier` */
    children: (Child<"identifier" | "operator_identifier" | "stable_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.spliceExpression()`: a `splice_expression`.
   *
   * ```text
   * (${ ((;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expression) [;…
   * ```
   */
  export interface SpliceExpression {
    /** The children, in order. Each is one of `_definition`, `annotated_type`, `applied_constructor_type`, `capture_pattern`, `capturing_type`, `compound_type`, … */
    children?: (
      | Child<
          | Kind.Definition
          | "annotated_type"
          | "applied_constructor_type"
          | "capture_pattern"
          | "capturing_type"
          | "compound_type"
          | "do_while_expression"
          | "existential_type"
          | Kind.Expression
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.stableIdentifier()`: a `stable_identifier`.
   *
   * ```text
   * ((identifier | operator_identifier) | stable_identifier) . (identifier | operator_identifier)
   * ```
   */
  export interface StableIdentifier {
    /** The children, in order. Each is one of `identifier`, `operator_identifier`, `stable_identifier` */
    children: (Child<"identifier" | "operator_identifier" | "stable_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.stableTypeIdentifier()`: a `stable_type_identifier`.
   *
   * ```text
   * ((identifier | operator_identifier) | stable_identifier) . type_identifier
   * ```
   */
  export interface StableTypeIdentifier {
    /** The children, in order. Each is one of `identifier`, `operator_identifier`, `stable_identifier`, `type_identifier` */
    children: (
      | Child<"identifier" | "operator_identifier" | "stable_identifier" | "type_identifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.string()`: a `string`.
   *
   * ```text
   * [escape_sequence…]
   * ```
   */
  export interface String {
    /** The children, in order. Each is `escape_sequence` */
    children?: (Child<"escape_sequence"> | Leaf | string)[];
  }
  /**
   * The input of `b.structuralType()`: a `structural_type`.
   *
   * ```text
   * { [([self_type] ;… | self_type) | [self_type] [;…] [;…]] }
   * ```
   */
  export interface StructuralType {
    /** The children, in order. Each is one of `_definition`, `do_while_expression`, `expression`, `self_type` */
    children?: (
      | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.templateBody()`: a `template_body`.
   *
   * ```text
   * (: ([self_type] (;… [(expression | do_while_expression) [[;…] (expression | do_while_expression)…] [[;…]]] | (expression | do_while_express…
   * ```
   */
  export interface TemplateBody {
    /** The children, in order. Each is one of `_definition`, `do_while_expression`, `expression`, `self_type` */
    children?: (
      | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.throwExpression()`: a `throw_expression`.
   *
   * ```text
   * throw (indented_block | indented_cases | (expression | do_while_expression))
   * ```
   */
  export interface ThrowExpression {
    /** The children, in order. Each is one of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    children: (
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.traitDefinition()`: a `trait_definition`.
   *
   * ```text
   * [annotation…] [modifiers] trait ‹name› [‹typeParameters›] [annotation…] [access_modifier] ‹classParameters› [‹extend›] [‹derive›] [‹body›] …
   * ```
   */
  export interface TraitDefinition {
    /** `template_body` */
    body?: Many<Child<"template_body">>;
    /** `class_parameters` */
    classParameters?: Many<Child<"class_parameters">>;
    /** One of `derives_clause`, `uses_clause` */
    derive?: Child<"derives_clause" | "uses_clause">;
    /** `extends_clause` */
    extend?: Child<"extends_clause">;
    /** One of `identifier`, `operator_identifier` */
    name: Child<"identifier" | "operator_identifier"> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `access_modifier`, `annotation`, `end_marker`, `modifiers` */
    children?: (
      | Child<"access_modifier" | "annotation" | "end_marker" | "modifiers">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.tryExpression()`: a `try_expression`.
   *
   * ```text
   * try ‹body› [catch_clause] [finally_clause] [end_marker]
   * ```
   */
  export interface TryExpression {
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    body:
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string;
    /** The children, in order. Each is one of `catch_clause`, `end_marker`, `finally_clause` */
    children?: (Child<"catch_clause" | "end_marker" | "finally_clause"> | Leaf | string)[];
  }
  /**
   * The input of `b.tupleExpression()`: a `tuple_expression`.
   *
   * ```text
   * ( expression , expression… [,] )
   * ```
   */
  export interface TupleExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.tuplePattern()`: a `tuple_pattern`.
   *
   * ```text
   * ( [,…] [,] )
   * ```
   */
  export interface TuplePattern {
    /** The children, in order. Each is `_pattern` */
    children: (Child<Kind.Pattern> | Leaf | string)[];
  }
  /**
   * The input of `b.tupleType()`: a `tuple_type`.
   *
   * ```text
   * ( (function_type | compound_type | capturing_type | infix_type | match_type | (annotated_type | (generic_type | projected_type | tuple_type…
   * ```
   */
  export interface TupleType {
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    children: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.typeArguments()`: a `type_arguments`.
   *
   * ```text
   * [ ((function_type | compound_type | capturing_type | infix_type | match_type | (annotated_type | (generic_type | projected_type | tuple_typ…
   * ```
   */
  export interface TypeArguments {
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `capture_set`, `capturing_type`, `compound_type`, `existential_type`, … */
    children?: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capture_set"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "named_type_argument"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.typeCaseClause()`: a `type_case_clause`.
   *
   * ```text
   * case (compound_type | capturing_type | infix_type | (annotated_type | (generic_type | projected_type | tuple_type | named_tuple_type | sing…
   * ```
   */
  export interface TypeCaseClause {
    /** One of `annotated_type`, `applied_constructor_type`, `capture_set`, `capturing_type`, `compound_type`, `existential_type`, …, or `->`, `=>`, `?->`, `?=>`. Leave it out for an empty `capture_set`. */
    body?: Many<
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capture_set"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string
      | "->"
      | "=>"
      | "?->"
      | "?=>"
    >;
    /** `capture_set`. Leave it out for an empty `capture_set`. */
    captureSet?: Child<"capture_set">;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    returnType:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** The children, in order. Each is one of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `generic_type`, `infix_type`, … */
    children: (
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "tuple_type"
          | "type_identifier"
          | "wildcard"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.typeDefinition()`: a `type_definition`.
   *
   * ```text
   * [annotation…] [modifiers] [opaque_modifier] type ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›] [‹bound›] [= ‹type›]
   * ```
   */
  export interface TypeDefinition {
    /** One of `context_bound`, `lower_bound`, `upper_bound`, or `,`, `:`, `{`, `}` */
    bound?: Many<Child<"context_bound" | "lower_bound" | "upper_bound"> | "," | ":" | "{" | "}">;
    /** `type_identifier` */
    name: Child<"type_identifier"> | Leaf | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capture_set`, `capturing_type`, `compound_type`, `existential_type`, …. Leave it out for an empty `capture_set`. */
    type?:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capture_set"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `annotation`, `capture_variable`, `modifiers`, `opaque_modifier` */
    children?: (
      | Child<"annotation" | "capture_variable" | "modifiers" | "opaque_modifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.typeLambda()`: a `type_lambda`.
   *
   * ```text
   * [ ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›] [‹bound›] [‹bound›] [, ‹name› [capture_variable] [‹typeParameters›] [‹bo…
   * ```
   */
  export interface TypeLambda {
    /** One of `context_bound`, `lower_bound`, `upper_bound`, `view_bound`, or `,`, `:`, `{`, `}` */
    bound?: Many<
      Child<"context_bound" | "lower_bound" | "upper_bound" | "view_bound"> | "," | ":" | "{" | "}"
    >;
    /** One of `identifier`, `operator_identifier`, `wildcard` */
    name: Many<Child<"identifier" | "operator_identifier" | "wildcard"> | Leaf | string>;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    returnType:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** `type_parameters` */
    typeParameters?: Many<Child<"type_parameters">>;
    /** The children, in order. Each is `capture_variable` */
    children?: (Child<"capture_variable"> | Leaf | string)[];
  }
  /**
   * The input of `b.typeParameters()`: a `type_parameters`.
   *
   * ```text
   * [ [annotation…] (covariant_type_parameter | contravariant_type_parameter | ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›]…
   * ```
   */
  export interface TypeParameters {
    /** One of `context_bound`, `lower_bound`, `upper_bound`, `view_bound`, or `,`, `:`, `{`, `}` */
    bound?: Many<
      Child<"context_bound" | "lower_bound" | "upper_bound" | "view_bound"> | "," | ":" | "{" | "}"
    >;
    /** One of `identifier`, `operator_identifier`, `wildcard` */
    name?: Many<Child<"identifier" | "operator_identifier" | "wildcard"> | Leaf | string>;
    /** `type_parameters` */
    typeParameters?: Many<Child<"type_parameters">>;
    /** The children, in order. Each is one of `annotation`, `capture_variable`, `contravariant_type_parameter`, `covariant_type_parameter`, `type_lambda` */
    children?: (
      | Child<
          | "annotation"
          | "capture_variable"
          | "contravariant_type_parameter"
          | "covariant_type_parameter"
          | "type_lambda"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.typedPattern()`: a `typed_pattern`.
   *
   * ```text
   * ‹pattern› : ‹type›
   * ```
   */
  export interface TypedPattern {
    /** `_pattern` */
    pattern: Child<Kind.Pattern> | Leaf | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.upperBound()`: a `upper_bound`.
   *
   * ```text
   * <: ‹type›
   * ```
   */
  export interface UpperBound {
    /** One of `annotated_type`, `applied_constructor_type`, `capture_set`, `capturing_type`, `compound_type`, `existential_type`, …. Leave it out for an empty `capture_set`. */
    type?:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capture_set"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.usesClause()`: a `uses_clause`.
   *
   * ```text
   * uses ‹type› [, ‹type›…]
   * ```
   */
  export interface UsesClause {
    /** One of `stable_type_identifier`, `type_identifier` */
    type: Many<Child<"stable_type_identifier" | "type_identifier"> | Leaf | string>;
  }
  /**
   * The input of `b.usingDirective()`: a `using_directive`.
   *
   * ```text
   * > using using_directive_key using_directive_value
   * ```
   */
  export interface UsingDirective {
    /** The children, in order. Each is one of `using_directive_key`, `using_directive_value` */
    children: (Child<"using_directive_key" | "using_directive_value"> | Leaf | string)[];
  }
  /**
   * The input of `b.valDeclaration()`: a `val_declaration`.
   *
   * ```text
   * [annotation…] [modifiers] val ‹name› [, ‹name›…] : ‹type›
   * ```
   */
  export interface ValDeclaration {
    /** One of `identifier`, `operator_identifier` */
    name: Many<Child<"identifier" | "operator_identifier"> | Leaf | string>;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** The children, in order. Each is one of `annotation`, `modifiers` */
    children?: Child<"annotation" | "modifiers">[];
  }
  /**
   * The input of `b.valDefinition()`: a `val_definition`.
   *
   * ```text
   * [annotation…] [modifiers] val ‹pattern› [: ‹type›] = ‹value› [end_marker]
   * ```
   */
  export interface ValDefinition {
    /** One of `boolean_literal`, `capture_pattern`, `case_class_pattern`, `character_literal`, `floating_point_literal`, `given_pattern`, … */
    pattern:
      | Child<
          | "boolean_literal"
          | "capture_pattern"
          | "case_class_pattern"
          | "character_literal"
          | "floating_point_literal"
          | "given_pattern"
          | "identifier"
          | "identifiers"
          | "infix_pattern"
          | "integer_literal"
          | "interpolated_string_expression"
          | "named_tuple_pattern"
          | "null_literal"
          | "operator_identifier"
          | "quote_expression"
          | "stable_identifier"
          | "string"
          | "tuple_pattern"
          | "unit"
          | "wildcard"
          | "xml_pattern"
        >
      | Leaf
      | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type?:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    value:
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string;
    /** The children, in order. Each is one of `annotation`, `end_marker`, `modifiers` */
    children?: (Child<"annotation" | "end_marker" | "modifiers"> | Leaf | string)[];
  }
  /**
   * The input of `b.varDeclaration()`: a `var_declaration`.
   *
   * ```text
   * [annotation…] [modifiers] var ‹name› [, ‹name›…] : ‹type›
   * ```
   */
  export interface VarDeclaration {
    /** One of `identifier`, `operator_identifier` */
    name: Many<Child<"identifier" | "operator_identifier"> | Leaf | string>;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** The children, in order. Each is one of `annotation`, `modifiers` */
    children?: Child<"annotation" | "modifiers">[];
  }
  /**
   * The input of `b.varDefinition()`: a `var_definition`.
   *
   * ```text
   * [annotation…] [modifiers] var ‹pattern› [: ‹type›] = ‹value› [end_marker]
   * ```
   */
  export interface VarDefinition {
    /** One of `boolean_literal`, `capture_pattern`, `case_class_pattern`, `character_literal`, `floating_point_literal`, `given_pattern`, … */
    pattern:
      | Child<
          | "boolean_literal"
          | "capture_pattern"
          | "case_class_pattern"
          | "character_literal"
          | "floating_point_literal"
          | "given_pattern"
          | "identifier"
          | "identifiers"
          | "infix_pattern"
          | "integer_literal"
          | "interpolated_string_expression"
          | "named_tuple_pattern"
          | "null_literal"
          | "operator_identifier"
          | "quote_expression"
          | "stable_identifier"
          | "string"
          | "tuple_pattern"
          | "unit"
          | "wildcard"
          | "xml_pattern"
        >
      | Leaf
      | string;
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type?:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    value:
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string;
    /** The children, in order. Each is one of `annotation`, `end_marker`, `modifiers` */
    children?: (Child<"annotation" | "end_marker" | "modifiers"> | Leaf | string)[];
  }
  /**
   * The input of `b.vararg()`: a `vararg`.
   *
   * ```text
   * ((infix_expression | prefix_expression | (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_expres…
   * ```
   */
  export interface Vararg {
    /** The children, in order. Each is one of `block`, `boolean_literal`, `call_expression`, `case_block`, `character_literal`, `field_expression`, … */
    children?: (
      | Child<
          | "block"
          | "boolean_literal"
          | "call_expression"
          | "case_block"
          | "character_literal"
          | "field_expression"
          | "floating_point_literal"
          | "generic_function"
          | "identifier"
          | "infix_expression"
          | "instance_expression"
          | "integer_literal"
          | "interpolated_string_expression"
          | "match_expression"
          | "method_value"
          | "null_literal"
          | "operator_identifier"
          | "parenthesized_expression"
          | Kind.Expression
          | "prefix_expression"
          | "quote_expression"
          | "splice_expression"
          | "string"
          | "tuple_expression"
          | "unit"
          | "wildcard"
          | "xml_expression"
        >
      | Leaf
      | string
    )[];
    /** Prints the `*` keyword. */
    "*"?: boolean;
  }
  /**
   * The input of `b.viewBound()`: a `view_bound`.
   *
   * ```text
   * <% ‹type›
   * ```
   */
  export interface ViewBound {
    /** One of `annotated_type`, `applied_constructor_type`, `capturing_type`, `compound_type`, `existential_type`, `function_type`, … */
    type:
      | Child<
          | "annotated_type"
          | "applied_constructor_type"
          | "capturing_type"
          | "compound_type"
          | "existential_type"
          | "function_type"
          | "generic_type"
          | "infix_type"
          | "literal_type"
          | "match_type"
          | "named_tuple_type"
          | "projected_type"
          | "singleton_type"
          | "stable_type_identifier"
          | "structural_type"
          | "tuple_type"
          | "type_identifier"
          | "type_lambda"
          | "wildcard"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.whileExpression()`: a `while_expression`.
   *
   * ```text
   * (while ‹condition› ‹body› | while ‹condition› ‹body› [end_marker])
   * ```
   */
  export interface WhileExpression {
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases` */
    body:
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string;
    /** One of `do_while_expression`, `expression`, `indented_block`, `indented_cases`, or `do` */
    condition: Many<
      | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
      | Leaf
      | string
      | "do"
    >;
    /** The children, in order. Each is `end_marker` */
    children?: (Child<"end_marker"> | Leaf | string)[];
    /** Prints the `while` keyword. */
    while?: boolean;
  }
  /**
   * The input of `b.withTemplateBody()`: a `with_template_body`.
   *
   * ```text
   * ([self_type] (;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expres…
   * ```
   */
  export interface WithTemplateBody {
    /** The children, in order. Each is one of `_definition`, `do_while_expression`, `expression`, `self_type` */
    children?: (
      | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.xmlAttribute()`: a `xml_attribute`.
   *
   * ```text
   * ‹key› = ‹value›
   * ```
   */
  export interface XmlAttribute {
    /** `xml_name` */
    key: Child<"xml_name"> | Leaf | string;
    /** One of `block`, `xml_string`. Leave it out for an empty `block`. */
    value?: Child<"block" | "xml_string"> | Leaf | string;
  }
  /**
   * The input of `b.xmlElement()`: a `xml_element`.
   *
   * ```text
   * < ‹name› [xml_attribute…] (/> | > [(xml_text | block | (xml_element | xml_comment | xml_cdata | xml_processing_instruction))…] </ xml_name …
   * ```
   */
  export interface XmlElement {
    /** `xml_name` */
    name: Child<"xml_name"> | Leaf | string;
    /** The children, in order. Each is one of `block`, `xml_attribute`, `xml_cdata`, `xml_comment`, `xml_element`, `xml_name`, … */
    children?: (
      | Child<
          | "block"
          | "xml_attribute"
          | "xml_cdata"
          | "xml_comment"
          | "xml_element"
          | "xml_name"
          | "xml_processing_instruction"
          | "xml_text"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.xmlExpression()`: a `xml_expression`.
   *
   * ```text
   * (xml_element | xml_comment | xml_cdata | xml_processing_instruction)…
   * ```
   */
  export interface XmlExpression {
    /** The children, in order. Each is one of `xml_cdata`, `xml_comment`, `xml_element`, `xml_processing_instruction` */
    children: (
      | Child<"xml_cdata" | "xml_comment" | "xml_element" | "xml_processing_instruction">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.xmlPattern()`: a `xml_pattern`.
   *
   * ```text
   * < ‹name› [xml_attribute…] (/> | > [(xml_text | { ((identifier | operator_identifier) | stable_identifier | interpolated_string_expression |…
   * ```
   */
  export interface XmlPattern {
    /** `xml_name` */
    name: Child<"xml_name"> | Leaf | string;
    /** The children, in order. Each is one of `boolean_literal`, `capture_pattern`, `case_class_pattern`, `character_literal`, `floating_point_literal`, `identifier`, … */
    children?: (
      | Child<
          | "boolean_literal"
          | "capture_pattern"
          | "case_class_pattern"
          | "character_literal"
          | "floating_point_literal"
          | "identifier"
          | "integer_literal"
          | "interpolated_string_expression"
          | "named_tuple_pattern"
          | "null_literal"
          | "operator_identifier"
          | "quote_expression"
          | "repeat_pattern"
          | "stable_identifier"
          | "string"
          | "tuple_pattern"
          | "wildcard"
          | "xml_attribute"
          | "xml_cdata"
          | "xml_comment"
          | "xml_name"
          | "xml_pattern"
          | "xml_processing_instruction"
          | "xml_text"
        >
      | Leaf
      | string
    )[];
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `access_modifier`.
   *
   * ```text
   * (private | protected) [access_qualifier]
   * ```
   *
   * Optional: `children`.
   * Keywords: `private`, `protected`.
   */
  accessModifier(
    input?: Input.AccessModifier | Child<"access_qualifier">[],
  ): Built<"access_modifier">;
  /**
   * Builds a `access_qualifier`.
   *
   * ```text
   * [ (identifier | operator_identifier) ]
   * ```
   *
   * Required: `children`.
   */
  accessQualifier(
    input: Input.AccessQualifier | (Child<"identifier" | "operator_identifier"> | Leaf | string)[],
  ): Built<"access_qualifier">;
  /**
   * Builds a `alternative_pattern`.
   *
   * ```text
   * |
   * ```
   *
   * Required: `children`.
   */
  alternativePattern(
    input: Input.AlternativePattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"alternative_pattern">;
  /**
   * Builds a `annotated_type`.
   *
   * ```text
   * ((generic_type | projected_type | tuple_type | named_tuple_type | singleton_type | stable_type_identifier | type_identifier | applied_const…
   * ```
   *
   * Required: `children`.
   */
  annotatedType(
    input:
      | Input.AnnotatedType
      | (
          | Child<
              | "annotation"
              | "applied_constructor_type"
              | "generic_type"
              | "literal_type"
              | "named_tuple_type"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "tuple_type"
              | "type_identifier"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"annotated_type">;
  /**
   * Builds a `annotation`.
   *
   * ```text
   * @ ‹name› ‹arguments›
   * ```
   *
   * Required: `name`.
   * Optional: `arguments`.
   */
  annotation(input: Input.Annotation): Built<"annotation">;
  /**
   * Builds a `applied_constructor_type`.
   *
   * ```text
   * (generic_type | projected_type | stable_type_identifier | type_identifier) arguments
   * ```
   *
   * Optional: `children`.
   */
  appliedConstructorType(
    input?:
      | Input.AppliedConstructorType
      | (
          | Child<
              | "arguments"
              | "generic_type"
              | "projected_type"
              | "stable_type_identifier"
              | "type_identifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"applied_constructor_type">;
  /**
   * Builds a `arguments`.
   *
   * ```text
   * ( ([(expression | vararg | capture_pattern) [, (expression | vararg | capture_pattern)…] [,]] | using expression [, expression…] [,]) )
   * ```
   *
   * Optional: `children`.
   * Keywords: `using`.
   */
  arguments(
    input?:
      | Input.Arguments
      | (Child<"capture_pattern" | Kind.Expression | "vararg"> | Leaf | string)[],
  ): Built<"arguments">;
  /**
   * Builds a `arrow_renamed_identifier`.
   *
   * ```text
   * ‹name› => ‹alias›
   * ```
   *
   * Required: `alias`, `name`.
   */
  arrowRenamedIdentifier(input: Input.ArrowRenamedIdentifier): Built<"arrow_renamed_identifier">;
  /**
   * Builds a `as_renamed_identifier`.
   *
   * ```text
   * ‹name› as ‹alias›
   * ```
   *
   * Required: `alias`, `name`.
   */
  asRenamedIdentifier(input: Input.AsRenamedIdentifier): Built<"as_renamed_identifier">;
  /**
   * Builds a `ascription_expression`.
   *
   * ```text
   * ((postfix_expression | (infix_expression | prefix_expression | (identifier | operator_identifier | literal | interpolated_string_expression…
   * ```
   *
   * Optional: `returnType`, `type`, `children`.
   */
  ascriptionExpression(
    input?:
      | Input.AscriptionExpression
      | (
          | Child<
              | "annotation"
              | "block"
              | "boolean_literal"
              | "call_expression"
              | "case_block"
              | "character_literal"
              | "field_expression"
              | "floating_point_literal"
              | "generic_function"
              | "identifier"
              | "infix_expression"
              | "instance_expression"
              | "integer_literal"
              | "interpolated_string_expression"
              | "match_expression"
              | "method_value"
              | "null_literal"
              | "operator_identifier"
              | "parenthesized_expression"
              | Kind.Expression
              | "postfix_expression"
              | "prefix_expression"
              | "quote_expression"
              | "splice_expression"
              | "string"
              | "tuple_expression"
              | "unit"
              | "wildcard"
              | "xml_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"ascription_expression">;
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
   * Builds a `binding`.
   *
   * ```text
   * [erased_modifier] (‹name› | wildcard) [: ‹type›]
   * ```
   *
   * Optional: `name`, `type`, `children`.
   */
  binding(
    input?: Input.Binding | (Child<"erased_modifier" | "wildcard"> | Leaf | string)[],
  ): Built<"binding">;
  /**
   * Builds a `bindings`.
   *
   * ```text
   * ( [binding [, binding…] [,]] )
   * ```
   *
   * Optional: `children`.
   */
  bindings(input?: Input.Bindings | Child<"binding">[]): Built<"bindings">;
  /**
   * Builds a `block`.
   *
   * ```text
   * { [(;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expression) [; […
   * ```
   *
   * Optional: `children`.
   */
  block(
    input?:
      | Input.Block
      | (Child<Kind.Definition | "do_while_expression" | Kind.Expression> | Leaf | string)[],
  ): Built<"block">;
  /**
   * A `boolean_literal`, from its text.
   *
   * ```text
   * (true | false)
   * ```
   */
  booleanLiteral(text?: string): Built<"boolean_literal">;
  /**
   * Builds a `call_expression`.
   *
   * ```text
   * (‹function› ‹arguments› | ‹function› : ‹arguments›)
   * ```
   *
   * Optional: `arguments`, `function`.
   */
  callExpression(input?: Input.CallExpression): Built<"call_expression">;
  /**
   * Builds a `capture_pattern`.
   *
   * ```text
   * ‹name› @ ‹pattern›
   * ```
   *
   * Required: `name`, `pattern`.
   */
  capturePattern(input: Input.CapturePattern): Built<"capture_pattern">;
  /**
   * Builds a `capture_ref`.
   *
   * ```text
   * ((identifier | operator_identifier) | stable_identifier | cap) [*] [. ((only | except) ‹typeArguments› | rd)…]
   * ```
   *
   * Optional: `typeArguments`, `children`.
   * Keywords: `*`, `cap`, `except`, `only`, `rd`.
   */
  captureRef(
    input?:
      | Input.CaptureRef
      | (Child<"identifier" | "operator_identifier" | "stable_identifier"> | Leaf | string)[],
  ): Built<"capture_ref">;
  /**
   * Builds a `capture_set`.
   *
   * ```text
   * { [capture_ref [, capture_ref…]] }
   * ```
   *
   * Optional: `children`.
   */
  captureSet(input?: Input.CaptureSet | Child<"capture_ref">[]): Built<"capture_set">;
  /**
   * Builds a `capturing_type`.
   *
   * ```text
   * (‹base› ^ ‹captureSet› | ‹base› ^)
   * ```
   *
   * Required: `base`.
   * Optional: `captureSet`.
   */
  capturingType(input: Input.CapturingType): Built<"capturing_type">;
  /**
   * Builds a `case_block`.
   *
   * ```text
   * ({ } | { case_clause… })
   * ```
   *
   * Optional: `children`.
   */
  caseBlock(input?: Input.CaseBlock | Child<"case_clause">[]): Built<"case_block">;
  /**
   * Builds a `case_class_pattern`.
   *
   * ```text
   * ‹type› [‹typeArguments›] ( [‹pattern›] )
   * ```
   *
   * Required: `type`.
   * Optional: `pattern`, `typeArguments`.
   */
  caseClassPattern(input: Input.CaseClassPattern): Built<"case_class_pattern">;
  /**
   * Builds a `case_clause`.
   *
   * ```text
   * case ‹pattern› [guard] => [‹body›]
   * ```
   *
   * Required: `pattern`.
   * Optional: `body`, `children`.
   */
  caseClause(input: Input.CaseClause): Built<"case_clause">;
  /**
   * Builds a `catch_clause`.
   *
   * ```text
   * catch ((indented_block | indented_cases | (expression | do_while_expression)) | case ‹pattern› [guard] => ‹body›)
   * ```
   *
   * Optional: `body`, `pattern`, `children`.
   */
  catchClause(
    input?:
      | Input.CatchClause
      | (
          | Child<
              | "do_while_expression"
              | Kind.Expression
              | "guard"
              | "indented_block"
              | "indented_cases"
            >
          | Leaf
          | string
        )[],
  ): Built<"catch_clause">;
  /**
   * Builds a `class_definition`.
   *
   * ```text
   * [annotation…] [modifiers] [case] class ‹name› [‹typeParameters›] [annotation…] [access_modifier] ‹classParameters› [‹extend›] [‹derive›] [‹…
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `classParameters`, `derive`, `extend`, `typeParameters`, `children`.
   * Keywords: `case`.
   */
  classDefinition(input: Input.ClassDefinition): Built<"class_definition">;
  /**
   * Builds a `class_parameter`.
   *
   * ```text
   * [annotation…] [modifiers] [val | var] ‹name› [: ‹type›] [= ‹defaultValue›]
   * ```
   *
   * Required: `name`.
   * Optional: `defaultValue`, `type`, `children`.
   * Keywords: `val`, `var`.
   */
  classParameter(input: Input.ClassParameter): Built<"class_parameter">;
  /**
   * Builds a `class_parameters`.
   *
   * ```text
   * ( (using (class_parameter [, class_parameter…] [,] | [erased_modifier] (lazy_parameter_type | (‹type› | repeated_parameter_type)) [, (lazy_…
   * ```
   *
   * Optional: `type`, `children`.
   * Keywords: `implicit`, `using`.
   */
  classParameters(
    input?:
      | Input.ClassParameters
      | (
          | Child<
              | "class_parameter"
              | "erased_modifier"
              | "lazy_parameter_type"
              | "repeated_parameter_type"
            >
          | Leaf
          | string
        )[],
  ): Built<"class_parameters">;
  /**
   * Builds a `colon_argument`.
   *
   * ```text
   * [‹lambdaStart›] (indented_block | indented_cases)
   * ```
   *
   * Required: `children`.
   * Optional: `lambdaStart`.
   */
  colonArgument(
    input: Input.ColonArgument | Child<"indented_block" | "indented_cases">[],
  ): Built<"colon_argument">;
  /**
   * Builds a `comment`.
   *
   * ```text
   * // (using_directive | ‹text›)
   * ```
   *
   * Optional: `children`.
   */
  comment(input?: Input.Comment | Child<"using_directive">[]): Built<"comment">;
  /**
   * Builds a `compilation_unit`.
   *
   * ```text
   * [comment] [(expression | do_while_expression) [; (expression | do_while_expression)…] [;]]
   * ```
   *
   * Optional: `children`.
   */
  compilationUnit(
    input?:
      | Input.CompilationUnit
      | (
          | Child<Kind.Definition | "comment" | "do_while_expression" | Kind.Expression>
          | Leaf
          | string
        )[],
  ): Built<"compilation_unit">;
  /**
   * Builds a `compound_type`.
   *
   * ```text
   * (‹base› with ‹extra›… | ‹base› refinement | ‹base› with ‹extra›… refinement)
   * ```
   *
   * Required: `base`.
   * Optional: `extra`, `children`.
   */
  compoundType(input: Input.CompoundType): Built<"compound_type">;
  /**
   * Builds a `context_bound`.
   *
   * ```text
   * ‹type› [as ‹name›]
   * ```
   *
   * Required: `type`.
   * Optional: `name`.
   */
  contextBound(input: Input.ContextBound): Built<"context_bound">;
  /**
   * Builds a `contravariant_type_parameter`.
   *
   * ```text
   * - ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›] [‹bound›] [‹bound›]
   * ```
   *
   * Required: `name`.
   * Optional: `bound`, `typeParameters`, `children`.
   */
  contravariantTypeParameter(
    input: Input.ContravariantTypeParameter,
  ): Built<"contravariant_type_parameter">;
  /**
   * Builds a `covariant_type_parameter`.
   *
   * ```text
   * + ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›] [‹bound›] [‹bound›]
   * ```
   *
   * Required: `name`.
   * Optional: `bound`, `typeParameters`, `children`.
   */
  covariantTypeParameter(input: Input.CovariantTypeParameter): Built<"covariant_type_parameter">;
  /**
   * Builds a `derives_clause`.
   *
   * ```text
   * derives ‹type› [, ‹type›…]
   * ```
   *
   * Required: `type`.
   */
  derivesClause(input: Input.DerivesClause): Built<"derives_clause">;
  /**
   * Builds a `do_while_expression`.
   *
   * ```text
   * do ‹body› while ‹condition›
   * ```
   *
   * Required: `body`.
   * Optional: `condition`.
   */
  doWhileExpression(input: Input.DoWhileExpression): Built<"do_while_expression">;
  /**
   * Builds a `early_defs`.
   *
   * ```text
   * { [([self_type] (;… [(expression | do_while_expression) [[;…] (expression | do_while_expression)…] [[;…]]] | (expression | do_while_express…
   * ```
   *
   * Optional: `children`.
   */
  earlyDefs(
    input?:
      | Input.EarlyDefs
      | (
          | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
          | Leaf
          | string
        )[],
  ): Built<"early_defs">;
  /**
   * A `end_marker`, from its text.
   *
   * ```text
   * (val | given | this | _end_ident)
   * ```
   */
  endMarker(text?: string): Built<"end_marker">;
  /**
   * Builds a `enum_body`.
   *
   * ```text
   * (: [self_type] (enum_case_definitions | expression) [; (enum_case_definitions | expression)…] [;] | { [self_type] [(enum_case_definitions |…
   * ```
   *
   * Optional: `children`.
   */
  enumBody(
    input?:
      | Input.EnumBody
      | (
          | Child<Kind.Definition | "enum_case_definitions" | Kind.Expression | "self_type">
          | Leaf
          | string
        )[],
  ): Built<"enum_body">;
  /**
   * Builds a `enum_case_definitions`.
   *
   * ```text
   * [annotation…] [modifiers] case (simple_enum_case [, simple_enum_case…] | full_enum_case)
   * ```
   *
   * Required: `children`.
   */
  enumCaseDefinitions(
    input:
      | Input.EnumCaseDefinitions
      | Child<"annotation" | "full_enum_case" | "modifiers" | "simple_enum_case">[],
  ): Built<"enum_case_definitions">;
  /**
   * Builds a `enum_definition`.
   *
   * ```text
   * [annotation…] [modifiers] enum ‹name› [‹typeParameters›] [annotation…] [access_modifier] ‹classParameters› [‹extend›] [‹derive›] ‹body› [en…
   * ```
   *
   * Required: `body`, `name`.
   * Optional: `classParameters`, `derive`, `extend`, `typeParameters`, `children`.
   */
  enumDefinition(input: Input.EnumDefinition): Built<"enum_definition">;
  /**
   * Builds a `enumerator`.
   *
   * ```text
   * ([case] (<- | ← | =) (expression | indented_block) [guard] | guard…)
   * ```
   *
   * Required: `children`.
   * Keywords: `case`.
   */
  enumerator(
    input:
      | Input.Enumerator
      | (Child<Kind.Pattern | Kind.Expression | "guard" | "indented_block"> | Leaf | string)[],
  ): Built<"enumerator">;
  /**
   * Builds a `enumerators`.
   *
   * ```text
   * enumerator [; enumerator…]
   * ```
   *
   * Required: `children`.
   */
  enumerators(input: Input.Enumerators | Child<"enumerator">[]): Built<"enumerators">;
  /**
   * Builds a `existential_type`.
   *
   * ```text
   * ‹type› forSome refinement
   * ```
   *
   * Required: `type`, `children`.
   */
  existentialType(input: Input.ExistentialType): Built<"existential_type">;
  /**
   * Builds a `export_declaration`.
   *
   * ```text
   * export (‹path› [. (given (function_type | compound_type | capturing_type | infix_type | match_type | annotated_type | literal_type | struct…
   * ```
   *
   * Optional: `path`, `children`.
   * Keywords: `given`.
   */
  exportDeclaration(
    input?:
      | Input.ExportDeclaration
      | (
          | Child<
              | "annotated_type"
              | "applied_constructor_type"
              | "as_renamed_identifier"
              | "capturing_type"
              | "compound_type"
              | "existential_type"
              | "function_type"
              | "generic_type"
              | "infix_type"
              | "literal_type"
              | "match_type"
              | "named_tuple_type"
              | "namespace_selectors"
              | "namespace_wildcard"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "structural_type"
              | "tuple_type"
              | "type_identifier"
              | "type_lambda"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"export_declaration">;
  /**
   * Builds a `extends_clause`.
   *
   * ```text
   * extends ‹type›
   * ```
   *
   * Optional: `arguments`, `type`.
   */
  extendsClause(input?: Input.ExtendsClause): Built<"extends_clause">;
  /**
   * Builds a `extension_definition`.
   *
   * ```text
   * extension [‹typeParameters›] ‹parameters› ‹body› [end_marker]
   * ```
   *
   * Required: `body`.
   * Optional: `parameters`, `typeParameters`, `children`.
   */
  extensionDefinition(input: Input.ExtensionDefinition): Built<"extension_definition">;
  /**
   * Builds a `field_expression`.
   *
   * ```text
   * ‹value› . ‹field›
   * ```
   *
   * Required: `field`.
   * Optional: `value`.
   */
  fieldExpression(input: Input.FieldExpression): Built<"field_expression">;
  /**
   * Builds a `finally_clause`.
   *
   * ```text
   * finally (indented_block | indented_cases | (expression | do_while_expression))
   * ```
   *
   * Required: `children`.
   */
  finallyClause(
    input:
      | Input.FinallyClause
      | (
          | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
          | Leaf
          | string
        )[],
  ): Built<"finally_clause">;
  /**
   * Builds a `for_expression`.
   *
   * ```text
   * (for ‹enumerators› (‹body› | do ‹body› | yield ‹body›) | for ‹enumerators› (do ‹body› | yield ‹body›) [end_marker])
   * ```
   *
   * Required: `body`, `enumerators`.
   * Optional: `children`.
   * Keywords: `do`, `for`, `yield`.
   */
  forExpression(input: Input.ForExpression): Built<"for_expression">;
  /**
   * Builds a `full_enum_case`.
   *
   * ```text
   * ‹name› [‹typeParameters›] ‹classParameters› [‹extend›]
   * ```
   *
   * Required: `classParameters`, `name`.
   * Optional: `extend`, `typeParameters`.
   */
  fullEnumCase(input: Input.FullEnumCase): Built<"full_enum_case">;
  /**
   * Builds a `function_declaration`.
   *
   * ```text
   * [annotation…] [modifiers] def ‹name› ‹parameters› [: ‹returnType›]
   * ```
   *
   * Required: `name`.
   * Optional: `parameters`, `returnType`, `children`.
   */
  functionDeclaration(input: Input.FunctionDeclaration): Built<"function_declaration">;
  /**
   * Builds a `function_definition`.
   *
   * ```text
   * [annotation…] [modifiers] def ‹name› ‹parameters› [: ‹returnType›] (= ‹body› | ‹body›) [end_marker]
   * ```
   *
   * Required: `body`, `name`.
   * Optional: `parameters`, `returnType`, `children`.
   */
  functionDefinition(input: Input.FunctionDefinition): Built<"function_definition">;
  /**
   * Builds a `function_type`.
   *
   * ```text
   * (‹typeParameters› (=> | ?=> | (-> | ?->)) [‹captureSet›] ‹returnType› | ‹parameterTypes› (=> | ?=> | (-> | ?->)) [‹captureSet›] ‹returnType…
   * ```
   *
   * Required: `returnType`.
   * Optional: `captureSet`, `parameterTypes`, `typeParameters`.
   */
  functionType(input: Input.FunctionType): Built<"function_type">;
  /**
   * Builds a `generic_function`.
   *
   * ```text
   * ‹function› ‹typeArguments›
   * ```
   *
   * Required: `function`, `typeArguments`.
   */
  genericFunction(input: Input.GenericFunction): Built<"generic_function">;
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
   * Builds a `given_conditional`.
   *
   * ```text
   * parameters
   * ```
   *
   * Optional: `type`, `children`.
   */
  givenConditional(
    input?:
      | Input.GivenConditional
      | (
          | Child<
              "erased_modifier" | "lazy_parameter_type" | "parameter" | "repeated_parameter_type"
            >
          | Leaf
          | string
        )[],
  ): Built<"given_conditional">;
  /**
   * Builds a `given_definition`.
   *
   * ```text
   * [annotation…] [modifiers] given [[‹name›] [‹typeParameters›] ‹parameters› :] [(given_conditional | type_parameters) =>…] (‹returnType› | ‹r…
   * ```
   *
   * Optional: `arguments`, `body`, `extra`, `name`, `parameters`, `returnType`, `typeParameters`, `children`.
   */
  givenDefinition(
    input?:
      | Input.GivenDefinition
      | (
          | Child<
              "annotation" | "end_marker" | "given_conditional" | "modifiers" | "type_parameters"
            >
          | Leaf
          | string
        )[],
  ): Built<"given_definition">;
  /**
   * Builds a `given_pattern`.
   *
   * ```text
   * given ‹type›
   * ```
   *
   * Required: `type`.
   */
  givenPattern(input: Input.GivenPattern): Built<"given_pattern">;
  /**
   * Builds a `guard`.
   *
   * ```text
   * if ‹condition›
   * ```
   *
   * Optional: `condition`.
   */
  guard(input?: Input.Guard): Built<"guard">;
  /**
   * A `identifier`, from its text.
   *
   * ```text
   * (‹text› [‹text›] | ‹text› | extension | this | super)
   * ```
   */
  identifier(text?: string): Built<"identifier">;
  /**
   * Builds a `identifiers`.
   *
   * ```text
   * identifier , identifier [, identifier…]
   * ```
   *
   * Required: `children`.
   */
  identifiers(
    input: Input.Identifiers | (Child<"identifier"> | Leaf | string)[],
  ): Built<"identifiers">;
  /**
   * Builds a `if_expression`.
   *
   * ```text
   * [inline_modifier] if (‹condition› ‹consequence› [[;] else ‹alternative›] | ‹condition› ‹consequence› [[;] else ‹alternative›] [end_marker])
   * ```
   *
   * Required: `condition`, `consequence`.
   * Optional: `alternative`, `children`.
   */
  ifExpression(input: Input.IfExpression): Built<"if_expression">;
  /**
   * Builds a `import_declaration`.
   *
   * ```text
   * import (‹path› [. (given (function_type | compound_type | capturing_type | infix_type | match_type | annotated_type | literal_type | struct…
   * ```
   *
   * Optional: `path`, `children`.
   * Keywords: `given`.
   */
  importDeclaration(
    input?:
      | Input.ImportDeclaration
      | (
          | Child<
              | "annotated_type"
              | "applied_constructor_type"
              | "as_renamed_identifier"
              | "capturing_type"
              | "compound_type"
              | "existential_type"
              | "function_type"
              | "generic_type"
              | "infix_type"
              | "literal_type"
              | "match_type"
              | "named_tuple_type"
              | "namespace_selectors"
              | "namespace_wildcard"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "structural_type"
              | "tuple_type"
              | "type_identifier"
              | "type_lambda"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"import_declaration">;
  /**
   * Builds a `indented_block`.
   *
   * ```text
   * ((;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expression) [; [;……
   * ```
   *
   * Optional: `children`.
   */
  indentedBlock(
    input?:
      | Input.IndentedBlock
      | (Child<Kind.Definition | "do_while_expression" | Kind.Expression> | Leaf | string)[],
  ): Built<"indented_block">;
  /**
   * Builds a `indented_cases`.
   *
   * ```text
   * case_clause…
   * ```
   *
   * Required: `children`.
   */
  indentedCases(input: Input.IndentedCases | Child<"case_clause">[]): Built<"indented_cases">;
  /**
   * Builds a `infix_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `operator`.
   * Optional: `left`, `right`.
   */
  infixExpression(input: Input.InfixExpression): Built<"infix_expression">;
  /**
   * Builds a `infix_pattern`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  infixPattern(input: Input.InfixPattern): Built<"infix_pattern">;
  /**
   * Builds a `infix_type`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   *
   * Required: `left`, `operator`, `right`.
   */
  infixType(input: Input.InfixType): Built<"infix_type">;
  /**
   * Builds a `instance_expression`.
   *
   * ```text
   * (new ((annotated_type | (generic_type | projected_type | tuple_type | named_tuple_type | singleton_type | stable_type_identifier | type_ide…
   * ```
   *
   * Required: `children`.
   * Optional: `arguments`, `earlyDefs`.
   * Keywords: `new`.
   */
  instanceExpression(
    input:
      | Input.InstanceExpression
      | (
          | Child<
              | "annotated_type"
              | "applied_constructor_type"
              | "compound_type"
              | "end_marker"
              | "generic_type"
              | "named_tuple_type"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "structural_type"
              | "template_body"
              | "tuple_type"
              | "type_identifier"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"instance_expression">;
  /**
   * Builds a `interpolated_string`.
   *
   * ```text
   * (" [(escape_sequence | interpolation)…] | """ [(escape_sequence | interpolation)…])
   * ```
   *
   * Optional: `children`.
   */
  interpolatedString(
    input?:
      | Input.InterpolatedString
      | (Child<"escape_sequence" | "interpolation"> | Leaf | string)[],
  ): Built<"interpolated_string">;
  /**
   * Builds a `interpolated_string_expression`.
   *
   * ```text
   * ‹interpolator› interpolated_string
   * ```
   *
   * Required: `interpolator`, `children`.
   */
  interpolatedStringExpression(
    input: Input.InterpolatedStringExpression,
  ): Built<"interpolated_string_expression">;
  /**
   * Builds a `interpolation`.
   *
   * ```text
   * $ (identifier | block | { capture_pattern })
   * ```
   *
   * Optional: `children`.
   */
  interpolation(
    input?:
      | Input.Interpolation
      | (Child<"block" | "capture_pattern" | "identifier"> | Leaf | string)[],
  ): Built<"interpolation">;
  /**
   * Builds a `lambda_expression`.
   *
   * ```text
   * ([‹typeParameters› =>] ‹parameters› (=> | ?=>) (indented_block | indented_cases | (expression | do_while_expression)) | ‹typeParameters› =>…
   * ```
   *
   * Optional: `parameters`, `typeParameters`, `children`.
   */
  lambdaExpression(
    input?:
      | Input.LambdaExpression
      | (
          | Child<
              | Kind.Definition
              | "do_while_expression"
              | Kind.Expression
              | "indented_block"
              | "indented_cases"
            >
          | Leaf
          | string
        )[],
  ): Built<"lambda_expression">;
  /**
   * Builds a `lazy_parameter_type`.
   *
   * ```text
   * (=> | (-> | ?->)) [‹captureSet›] ‹type›
   * ```
   *
   * Required: `type`.
   * Optional: `captureSet`.
   */
  lazyParameterType(input: Input.LazyParameterType): Built<"lazy_parameter_type">;
  /**
   * Builds a `literal_type`.
   *
   * ```text
   * (integer_literal | floating_point_literal | boolean_literal | character_literal | string)
   * ```
   *
   * Required: `children`.
   */
  literalType(
    input:
      | Input.LiteralType
      | (
          | Child<
              | "boolean_literal"
              | "character_literal"
              | "floating_point_literal"
              | "integer_literal"
              | "string"
            >
          | Leaf
          | string
        )[],
  ): Built<"literal_type">;
  /**
   * Builds a `lower_bound`.
   *
   * ```text
   * >: ‹type›
   * ```
   *
   * Optional: `type`.
   */
  lowerBound(input?: Input.LowerBound): Built<"lower_bound">;
  /**
   * Builds a `macro_body`.
   *
   * ```text
   * macro (infix_expression | prefix_expression | (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_e…
   * ```
   *
   * Optional: `children`.
   */
  macroBody(
    input?:
      | Input.MacroBody
      | (
          | Child<
              | "block"
              | "boolean_literal"
              | "call_expression"
              | "case_block"
              | "character_literal"
              | "field_expression"
              | "floating_point_literal"
              | "generic_function"
              | "identifier"
              | "infix_expression"
              | "instance_expression"
              | "integer_literal"
              | "interpolated_string_expression"
              | "match_expression"
              | "method_value"
              | "null_literal"
              | "operator_identifier"
              | "parenthesized_expression"
              | Kind.Expression
              | "prefix_expression"
              | "quote_expression"
              | "splice_expression"
              | "string"
              | "tuple_expression"
              | "unit"
              | "wildcard"
              | "xml_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"macro_body">;
  /**
   * Builds a `match_expression`.
   *
   * ```text
   * ([inline_modifier] ‹value› match (‹body› | ‹body› [end_marker]) | ‹value› . match ‹body› [end_marker])
   * ```
   *
   * Required: `body`, `value`.
   * Optional: `children`.
   * Keywords: `match`.
   */
  matchExpression(input: Input.MatchExpression): Built<"match_expression">;
  /**
   * Builds a `match_type`.
   *
   * ```text
   * (compound_type | capturing_type | infix_type | (annotated_type | (generic_type | projected_type | tuple_type | named_tuple_type | singleton…
   * ```
   *
   * Required: `children`.
   */
  matchType(
    input:
      | Input.MatchType
      | (
          | Child<
              | "annotated_type"
              | "applied_constructor_type"
              | "capturing_type"
              | "compound_type"
              | "generic_type"
              | "infix_type"
              | "literal_type"
              | "named_tuple_type"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "tuple_type"
              | "type_case_clause"
              | "type_identifier"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"match_type">;
  /**
   * Builds a `method_value`.
   *
   * ```text
   * (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_expression | wildcard | block | splice_expressi…
   * ```
   *
   * Optional: `children`.
   */
  methodValue(
    input?:
      | Input.MethodValue
      | (
          | Child<
              | "block"
              | "boolean_literal"
              | "call_expression"
              | "case_block"
              | "character_literal"
              | "field_expression"
              | "floating_point_literal"
              | "generic_function"
              | "identifier"
              | "instance_expression"
              | "integer_literal"
              | "interpolated_string_expression"
              | "match_expression"
              | "method_value"
              | "null_literal"
              | "operator_identifier"
              | "parenthesized_expression"
              | Kind.Expression
              | "quote_expression"
              | "splice_expression"
              | "string"
              | "tuple_expression"
              | "unit"
              | "wildcard"
              | "xml_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"method_value">;
  /**
   * Builds a `modifiers`.
   *
   * ```text
   * (abstract | final | sealed | implicit | lazy | override | access_modifier | inline_modifier | erased_modifier | infix_modifier | into_modif…
   * ```
   *
   * Optional: `children`.
   * Keywords: `abstract`, `final`, `implicit`, `lazy`, `override`, `sealed`.
   */
  modifiers(
    input?:
      | Input.Modifiers
      | (
          | Child<
              | "access_modifier"
              | "consume_modifier"
              | "erased_modifier"
              | "infix_modifier"
              | "inline_modifier"
              | "into_modifier"
              | "open_modifier"
              | "tracked_modifier"
              | "transparent_modifier"
              | "update_modifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"modifiers">;
  /**
   * Builds a `name_and_type`.
   *
   * ```text
   * [erased_modifier] ‹name› : ‹type›
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `children`.
   */
  nameAndType(input: Input.NameAndType): Built<"name_and_type">;
  /**
   * Builds a `named_pattern`.
   *
   * ```text
   * (identifier | operator_identifier) =
   * ```
   *
   * Required: `children`.
   */
  namedPattern(
    input: Input.NamedPattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"named_pattern">;
  /**
   * Builds a `named_tuple_pattern`.
   *
   * ```text
   * ( named_pattern [, named_pattern…] [,] )
   * ```
   *
   * Required: `children`.
   */
  namedTuplePattern(
    input: Input.NamedTuplePattern | Child<"named_pattern">[],
  ): Built<"named_tuple_pattern">;
  /**
   * Builds a `named_tuple_type`.
   *
   * ```text
   * ( name_and_type [, name_and_type…] [,] )
   * ```
   *
   * Required: `children`.
   */
  namedTupleType(input: Input.NamedTupleType | Child<"name_and_type">[]): Built<"named_tuple_type">;
  /**
   * Builds a `named_type_argument`.
   *
   * ```text
   * ‹name› = ‹type›
   * ```
   *
   * Required: `name`, `type`.
   */
  namedTypeArgument(input: Input.NamedTypeArgument): Built<"named_type_argument">;
  /**
   * Builds a `namespace_selectors`.
   *
   * ```text
   * { (given (function_type | compound_type | capturing_type | infix_type | match_type | (annotated_type | (generic_type | projected_type | tup…
   * ```
   *
   * Optional: `children`.
   * Keywords: `given`.
   */
  namespaceSelectors(
    input?:
      | Input.NamespaceSelectors
      | (
          | Child<
              | "annotated_type"
              | "applied_constructor_type"
              | "arrow_renamed_identifier"
              | "as_renamed_identifier"
              | "capturing_type"
              | "compound_type"
              | "existential_type"
              | "function_type"
              | "generic_type"
              | "identifier"
              | "infix_type"
              | "literal_type"
              | "match_type"
              | "named_tuple_type"
              | "namespace_wildcard"
              | "operator_identifier"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "structural_type"
              | "tuple_type"
              | "type_identifier"
              | "type_lambda"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"namespace_selectors">;
  /**
   * A `namespace_wildcard`, from its text.
   *
   * ```text
   * (* | _ | given)
   * ```
   */
  namespaceWildcard(text?: string): Built<"namespace_wildcard">;
  /**
   * Builds a `object_definition`.
   *
   * ```text
   * [annotation…] [modifiers] [case] object ‹name› [‹extend›] [‹derive›] [‹body›] [end_marker]
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `derive`, `extend`, `children`.
   * Keywords: `case`.
   */
  objectDefinition(input: Input.ObjectDefinition): Built<"object_definition">;
  /**
   * A `operator_identifier`, from its text.
   *
   * ```text
   * (* | ‹text›)
   * ```
   */
  operatorIdentifier(text?: string): Built<"operator_identifier">;
  /**
   * Builds a `package_clause`.
   *
   * ```text
   * package ‹name› [‹body›] [end_marker]
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   */
  packageClause(input: Input.PackageClause): Built<"package_clause">;
  /**
   * Builds a `package_identifier`.
   *
   * ```text
   * ((identifier | operator_identifier) | identifier) [. ((identifier | operator_identifier) | identifier)…]
   * ```
   *
   * Required: `children`.
   */
  packageIdentifier(
    input:
      | Input.PackageIdentifier
      | (Child<"identifier" | "operator_identifier"> | Leaf | string)[],
  ): Built<"package_identifier">;
  /**
   * Builds a `package_object`.
   *
   * ```text
   * package object ‹name› [‹extend›] [‹derive›] [‹body›] [end_marker]
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `derive`, `extend`, `children`.
   */
  packageObject(input: Input.PackageObject): Built<"package_object">;
  /**
   * Builds a `parameter`.
   *
   * ```text
   * [annotation…] [inline_modifier] [erased_modifier | consume_modifier] [tracked_modifier] [val | var] ‹name› : ‹type› [= ‹defaultValue›]
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `defaultValue`, `children`.
   * Keywords: `val`, `var`.
   */
  parameter(input: Input.Parameter): Built<"parameter">;
  /**
   * Builds a `parameter_types`.
   *
   * ```text
   * ((annotated_type | (generic_type | projected_type | tuple_type | named_tuple_type | singleton_type | stable_type_identifier | type_identifi…
   * ```
   *
   * Optional: `type`, `children`.
   */
  parameterTypes(
    input?:
      | Input.ParameterTypes
      | (
          | Child<
              | "annotated_type"
              | "applied_constructor_type"
              | "capturing_type"
              | "compound_type"
              | "erased_modifier"
              | "generic_type"
              | "infix_type"
              | "lazy_parameter_type"
              | "named_tuple_type"
              | "projected_type"
              | "repeated_parameter_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "tuple_type"
              | "type_identifier"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"parameter_types">;
  /**
   * Builds a `parameters`.
   *
   * ```text
   * (( [implicit] [parameter [, parameter…] [,]] ) | ( using (parameter [, parameter…] [,] | [erased_modifier] (lazy_parameter_type | (‹type› |…
   * ```
   *
   * Optional: `type`, `children`.
   * Keywords: `implicit`, `using`.
   */
  parameters(
    input?:
      | Input.Parameters
      | (
          | Child<
              "erased_modifier" | "lazy_parameter_type" | "parameter" | "repeated_parameter_type"
            >
          | Leaf
          | string
        )[],
  ): Built<"parameters">;
  /**
   * Builds a `parenthesized_expression`.
   *
   * ```text
   * ( expression [,] )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedExpression(
    input: Input.ParenthesizedExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"parenthesized_expression">;
  /**
   * Builds a `postfix_expression`.
   *
   * ```text
   * ((infix_expression | prefix_expression | (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_expres…
   * ```
   *
   * Optional: `children`.
   */
  postfixExpression(
    input?:
      | Input.PostfixExpression
      | (
          | Child<
              | "block"
              | "boolean_literal"
              | "call_expression"
              | "case_block"
              | "character_literal"
              | "field_expression"
              | "floating_point_literal"
              | "generic_function"
              | "identifier"
              | "infix_expression"
              | "instance_expression"
              | "integer_literal"
              | "interpolated_string_expression"
              | "match_expression"
              | "method_value"
              | "null_literal"
              | "operator_identifier"
              | "parenthesized_expression"
              | Kind.Expression
              | "prefix_expression"
              | "quote_expression"
              | "splice_expression"
              | "string"
              | "tuple_expression"
              | "unit"
              | "wildcard"
              | "xml_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"postfix_expression">;
  /**
   * Builds a `prefix_expression`.
   *
   * ```text
   * (+ | - | ! | ~) (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_expression | wildcard | block |…
   * ```
   *
   * Optional: `children`.
   * Keywords: `!`.
   */
  prefixExpression(
    input?:
      | Input.PrefixExpression
      | (
          | Child<
              | "block"
              | "boolean_literal"
              | "call_expression"
              | "case_block"
              | "character_literal"
              | "field_expression"
              | "floating_point_literal"
              | "generic_function"
              | "identifier"
              | "instance_expression"
              | "integer_literal"
              | "interpolated_string_expression"
              | "match_expression"
              | "method_value"
              | "null_literal"
              | "operator_identifier"
              | "parenthesized_expression"
              | Kind.Expression
              | "quote_expression"
              | "splice_expression"
              | "string"
              | "tuple_expression"
              | "unit"
              | "wildcard"
              | "xml_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"prefix_expression">;
  /**
   * Builds a `projected_type`.
   *
   * ```text
   * ‹type› # ‹selector›
   * ```
   *
   * Required: `selector`, `type`.
   */
  projectedType(input: Input.ProjectedType): Built<"projected_type">;
  /**
   * Builds a `quote_expression`.
   *
   * ```text
   * ' ({ [;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expression) [;…
   * ```
   *
   * Optional: `children`.
   */
  quoteExpression(
    input?:
      | Input.QuoteExpression
      | (
          | Child<
              | Kind.Definition
              | "annotated_type"
              | "applied_constructor_type"
              | "capturing_type"
              | "compound_type"
              | "do_while_expression"
              | "existential_type"
              | Kind.Expression
              | "function_type"
              | "generic_type"
              | "infix_type"
              | "literal_type"
              | "match_type"
              | "named_tuple_type"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "structural_type"
              | "tuple_type"
              | "type_identifier"
              | "type_lambda"
            >
          | Leaf
          | string
        )[],
  ): Built<"quote_expression">;
  /**
   * Builds a `refinement`.
   *
   * ```text
   * template_body
   * ```
   *
   * Optional: `children`.
   */
  refinement(
    input?:
      | Input.Refinement
      | (
          | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
          | Leaf
          | string
        )[],
  ): Built<"refinement">;
  /**
   * Builds a `repeat_pattern`.
   *
   * ```text
   * ‹pattern› *
   * ```
   *
   * Required: `pattern`.
   */
  repeatPattern(input: Input.RepeatPattern): Built<"repeat_pattern">;
  /**
   * Builds a `repeated_parameter_type`.
   *
   * ```text
   * ‹type› *
   * ```
   *
   * Required: `type`.
   */
  repeatedParameterType(input: Input.RepeatedParameterType): Built<"repeated_parameter_type">;
  /**
   * Builds a `return_expression`.
   *
   * ```text
   * return [expression | do_while_expression]
   * ```
   *
   * Optional: `children`.
   */
  returnExpression(
    input?:
      | Input.ReturnExpression
      | (Child<"do_while_expression" | Kind.Expression> | Leaf | string)[],
  ): Built<"return_expression">;
  /**
   * Builds a `self_type`.
   *
   * ```text
   * (identifier | operator_identifier | wildcard) [: (function_type | compound_type | capturing_type | infix_type | match_type | (annotated_typ…
   * ```
   *
   * Required: `children`.
   */
  selfType(
    input:
      | Input.SelfType
      | (
          | Child<
              | "annotated_type"
              | "applied_constructor_type"
              | "capturing_type"
              | "compound_type"
              | "existential_type"
              | "function_type"
              | "generic_type"
              | "identifier"
              | "infix_type"
              | "literal_type"
              | "match_type"
              | "named_tuple_type"
              | "operator_identifier"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "structural_type"
              | "tuple_type"
              | "type_identifier"
              | "type_lambda"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"self_type">;
  /**
   * Builds a `simple_enum_case`.
   *
   * ```text
   * ‹name› [‹extend›]
   * ```
   *
   * Required: `name`.
   * Optional: `extend`.
   */
  simpleEnumCase(input: Input.SimpleEnumCase): Built<"simple_enum_case">;
  /**
   * Builds a `singleton_type`.
   *
   * ```text
   * ((identifier | operator_identifier) | stable_identifier) . type
   * ```
   *
   * Required: `children`.
   */
  singletonType(
    input:
      | Input.SingletonType
      | (Child<"identifier" | "operator_identifier" | "stable_identifier"> | Leaf | string)[],
  ): Built<"singleton_type">;
  /**
   * Builds a `splice_expression`.
   *
   * ```text
   * (${ ((;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expression) [;…
   * ```
   *
   * Optional: `children`.
   */
  spliceExpression(
    input?:
      | Input.SpliceExpression
      | (
          | Child<
              | Kind.Definition
              | "annotated_type"
              | "applied_constructor_type"
              | "capture_pattern"
              | "capturing_type"
              | "compound_type"
              | "do_while_expression"
              | "existential_type"
              | Kind.Expression
              | "function_type"
              | "generic_type"
              | "infix_type"
              | "literal_type"
              | "match_type"
              | "named_tuple_type"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "structural_type"
              | "tuple_type"
              | "type_identifier"
              | "type_lambda"
            >
          | Leaf
          | string
        )[],
  ): Built<"splice_expression">;
  /**
   * Builds a `stable_identifier`.
   *
   * ```text
   * ((identifier | operator_identifier) | stable_identifier) . (identifier | operator_identifier)
   * ```
   *
   * Required: `children`.
   */
  stableIdentifier(
    input:
      | Input.StableIdentifier
      | (Child<"identifier" | "operator_identifier" | "stable_identifier"> | Leaf | string)[],
  ): Built<"stable_identifier">;
  /**
   * Builds a `stable_type_identifier`.
   *
   * ```text
   * ((identifier | operator_identifier) | stable_identifier) . type_identifier
   * ```
   *
   * Required: `children`.
   */
  stableTypeIdentifier(
    input:
      | Input.StableTypeIdentifier
      | (
          | Child<"identifier" | "operator_identifier" | "stable_identifier" | "type_identifier">
          | Leaf
          | string
        )[],
  ): Built<"stable_type_identifier">;
  /**
   * Builds a `string`.
   *
   * ```text
   * [escape_sequence…]
   * ```
   *
   * Optional: `children`.
   */
  string(input?: Input.String | (Child<"escape_sequence"> | Leaf | string)[]): Built<"string">;
  /**
   * Builds a `structural_type`.
   *
   * ```text
   * { [([self_type] ;… | self_type) | [self_type] [;…] [;…]] }
   * ```
   *
   * Optional: `children`.
   */
  structuralType(
    input?:
      | Input.StructuralType
      | (
          | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
          | Leaf
          | string
        )[],
  ): Built<"structural_type">;
  /**
   * Builds a `template_body`.
   *
   * ```text
   * (: ([self_type] (;… [(expression | do_while_expression) [[;…] (expression | do_while_expression)…] [[;…]]] | (expression | do_while_express…
   * ```
   *
   * Optional: `children`.
   */
  templateBody(
    input?:
      | Input.TemplateBody
      | (
          | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
          | Leaf
          | string
        )[],
  ): Built<"template_body">;
  /**
   * Builds a `throw_expression`.
   *
   * ```text
   * throw (indented_block | indented_cases | (expression | do_while_expression))
   * ```
   *
   * Required: `children`.
   */
  throwExpression(
    input:
      | Input.ThrowExpression
      | (
          | Child<"do_while_expression" | Kind.Expression | "indented_block" | "indented_cases">
          | Leaf
          | string
        )[],
  ): Built<"throw_expression">;
  /**
   * Builds a `trait_definition`.
   *
   * ```text
   * [annotation…] [modifiers] trait ‹name› [‹typeParameters›] [annotation…] [access_modifier] ‹classParameters› [‹extend›] [‹derive›] [‹body›] …
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `classParameters`, `derive`, `extend`, `typeParameters`, `children`.
   */
  traitDefinition(input: Input.TraitDefinition): Built<"trait_definition">;
  /**
   * Builds a `try_expression`.
   *
   * ```text
   * try ‹body› [catch_clause] [finally_clause] [end_marker]
   * ```
   *
   * Required: `body`.
   * Optional: `children`.
   */
  tryExpression(input: Input.TryExpression): Built<"try_expression">;
  /**
   * Builds a `tuple_expression`.
   *
   * ```text
   * ( expression , expression… [,] )
   * ```
   *
   * Required: `children`.
   */
  tupleExpression(
    input: Input.TupleExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"tuple_expression">;
  /**
   * Builds a `tuple_pattern`.
   *
   * ```text
   * ( [,…] [,] )
   * ```
   *
   * Required: `children`.
   */
  tuplePattern(
    input: Input.TuplePattern | (Child<Kind.Pattern> | Leaf | string)[],
  ): Built<"tuple_pattern">;
  /**
   * Builds a `tuple_type`.
   *
   * ```text
   * ( (function_type | compound_type | capturing_type | infix_type | match_type | (annotated_type | (generic_type | projected_type | tuple_type…
   * ```
   *
   * Required: `children`.
   */
  tupleType(
    input:
      | Input.TupleType
      | (
          | Child<
              | "annotated_type"
              | "applied_constructor_type"
              | "capturing_type"
              | "compound_type"
              | "existential_type"
              | "function_type"
              | "generic_type"
              | "infix_type"
              | "literal_type"
              | "match_type"
              | "named_tuple_type"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "structural_type"
              | "tuple_type"
              | "type_identifier"
              | "type_lambda"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"tuple_type">;
  /**
   * Builds a `type_arguments`.
   *
   * ```text
   * [ ((function_type | compound_type | capturing_type | infix_type | match_type | (annotated_type | (generic_type | projected_type | tuple_typ…
   * ```
   *
   * Optional: `children`.
   */
  typeArguments(
    input?:
      | Input.TypeArguments
      | (
          | Child<
              | "annotated_type"
              | "applied_constructor_type"
              | "capture_set"
              | "capturing_type"
              | "compound_type"
              | "existential_type"
              | "function_type"
              | "generic_type"
              | "infix_type"
              | "literal_type"
              | "match_type"
              | "named_tuple_type"
              | "named_type_argument"
              | "projected_type"
              | "singleton_type"
              | "stable_type_identifier"
              | "structural_type"
              | "tuple_type"
              | "type_identifier"
              | "type_lambda"
              | "wildcard"
            >
          | Leaf
          | string
        )[],
  ): Built<"type_arguments">;
  /**
   * Builds a `type_case_clause`.
   *
   * ```text
   * case (compound_type | capturing_type | infix_type | (annotated_type | (generic_type | projected_type | tuple_type | named_tuple_type | sing…
   * ```
   *
   * Required: `returnType`, `children`.
   * Optional: `body`, `captureSet`.
   */
  typeCaseClause(input: Input.TypeCaseClause): Built<"type_case_clause">;
  /**
   * Builds a `type_definition`.
   *
   * ```text
   * [annotation…] [modifiers] [opaque_modifier] type ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›] [‹bound›] [= ‹type›]
   * ```
   *
   * Required: `name`.
   * Optional: `bound`, `type`, `typeParameters`, `children`.
   */
  typeDefinition(input: Input.TypeDefinition): Built<"type_definition">;
  /**
   * Builds a `type_lambda`.
   *
   * ```text
   * [ ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›] [‹bound›] [‹bound›] [, ‹name› [capture_variable] [‹typeParameters›] [‹bo…
   * ```
   *
   * Required: `name`, `returnType`.
   * Optional: `bound`, `typeParameters`, `children`.
   */
  typeLambda(input: Input.TypeLambda): Built<"type_lambda">;
  /**
   * Builds a `type_parameters`.
   *
   * ```text
   * [ [annotation…] (covariant_type_parameter | contravariant_type_parameter | ‹name› [capture_variable] [‹typeParameters›] [‹bound›] [‹bound›]…
   * ```
   *
   * Optional: `bound`, `name`, `typeParameters`, `children`.
   */
  typeParameters(
    input?:
      | Input.TypeParameters
      | (
          | Child<
              | "annotation"
              | "capture_variable"
              | "contravariant_type_parameter"
              | "covariant_type_parameter"
              | "type_lambda"
            >
          | Leaf
          | string
        )[],
  ): Built<"type_parameters">;
  /**
   * Builds a `typed_pattern`.
   *
   * ```text
   * ‹pattern› : ‹type›
   * ```
   *
   * Required: `pattern`, `type`.
   */
  typedPattern(input: Input.TypedPattern): Built<"typed_pattern">;
  /**
   * A `unit`, from its text.
   *
   * ```text
   * ( )
   * ```
   */
  unit(text?: string): Built<"unit">;
  /**
   * Builds a `upper_bound`.
   *
   * ```text
   * <: ‹type›
   * ```
   *
   * Optional: `type`.
   */
  upperBound(input?: Input.UpperBound): Built<"upper_bound">;
  /**
   * Builds a `uses_clause`.
   *
   * ```text
   * uses ‹type› [, ‹type›…]
   * ```
   *
   * Required: `type`.
   */
  usesClause(input: Input.UsesClause): Built<"uses_clause">;
  /**
   * Builds a `using_directive`.
   *
   * ```text
   * > using using_directive_key using_directive_value
   * ```
   *
   * Required: `children`.
   */
  usingDirective(
    input:
      | Input.UsingDirective
      | (Child<"using_directive_key" | "using_directive_value"> | Leaf | string)[],
  ): Built<"using_directive">;
  /**
   * Builds a `val_declaration`.
   *
   * ```text
   * [annotation…] [modifiers] val ‹name› [, ‹name›…] : ‹type›
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `children`.
   */
  valDeclaration(input: Input.ValDeclaration): Built<"val_declaration">;
  /**
   * Builds a `val_definition`.
   *
   * ```text
   * [annotation…] [modifiers] val ‹pattern› [: ‹type›] = ‹value› [end_marker]
   * ```
   *
   * Required: `pattern`, `value`.
   * Optional: `type`, `children`.
   */
  valDefinition(input: Input.ValDefinition): Built<"val_definition">;
  /**
   * Builds a `var_declaration`.
   *
   * ```text
   * [annotation…] [modifiers] var ‹name› [, ‹name›…] : ‹type›
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `children`.
   */
  varDeclaration(input: Input.VarDeclaration): Built<"var_declaration">;
  /**
   * Builds a `var_definition`.
   *
   * ```text
   * [annotation…] [modifiers] var ‹pattern› [: ‹type›] = ‹value› [end_marker]
   * ```
   *
   * Required: `pattern`, `value`.
   * Optional: `type`, `children`.
   */
  varDefinition(input: Input.VarDefinition): Built<"var_definition">;
  /**
   * Builds a `vararg`.
   *
   * ```text
   * ((infix_expression | prefix_expression | (identifier | operator_identifier | literal | interpolated_string_expression | unit | tuple_expres…
   * ```
   *
   * Optional: `children`.
   * Keywords: `*`.
   */
  vararg(
    input?:
      | Input.Vararg
      | (
          | Child<
              | "block"
              | "boolean_literal"
              | "call_expression"
              | "case_block"
              | "character_literal"
              | "field_expression"
              | "floating_point_literal"
              | "generic_function"
              | "identifier"
              | "infix_expression"
              | "instance_expression"
              | "integer_literal"
              | "interpolated_string_expression"
              | "match_expression"
              | "method_value"
              | "null_literal"
              | "operator_identifier"
              | "parenthesized_expression"
              | Kind.Expression
              | "prefix_expression"
              | "quote_expression"
              | "splice_expression"
              | "string"
              | "tuple_expression"
              | "unit"
              | "wildcard"
              | "xml_expression"
            >
          | Leaf
          | string
        )[],
  ): Built<"vararg">;
  /**
   * Builds a `view_bound`.
   *
   * ```text
   * <% ‹type›
   * ```
   *
   * Required: `type`.
   */
  viewBound(input: Input.ViewBound): Built<"view_bound">;
  /**
   * Builds a `while_expression`.
   *
   * ```text
   * (while ‹condition› ‹body› | while ‹condition› ‹body› [end_marker])
   * ```
   *
   * Required: `body`, `condition`.
   * Optional: `children`.
   * Keywords: `while`.
   */
  whileExpression(input: Input.WhileExpression): Built<"while_expression">;
  /**
   * A `wildcard`, from its text.
   *
   * ```text
   * _
   * ```
   */
  wildcard(text?: string): Built<"wildcard">;
  /**
   * Builds a `with_template_body`.
   *
   * ```text
   * ([self_type] (;… [(expression | do_while_expression) [; [;…] (expression | do_while_expression)…] [; [;…]]] | (expression | do_while_expres…
   * ```
   *
   * Optional: `children`.
   */
  withTemplateBody(
    input?:
      | Input.WithTemplateBody
      | (
          | Child<Kind.Definition | "do_while_expression" | Kind.Expression | "self_type">
          | Leaf
          | string
        )[],
  ): Built<"with_template_body">;
  /**
   * Builds a `xml_attribute`.
   *
   * ```text
   * ‹key› = ‹value›
   * ```
   *
   * Required: `key`.
   * Optional: `value`.
   */
  xmlAttribute(input: Input.XmlAttribute): Built<"xml_attribute">;
  /**
   * Builds a `xml_element`.
   *
   * ```text
   * < ‹name› [xml_attribute…] (/> | > [(xml_text | block | (xml_element | xml_comment | xml_cdata | xml_processing_instruction))…] </ xml_name …
   * ```
   *
   * Required: `name`.
   * Optional: `children`.
   */
  xmlElement(input: Input.XmlElement): Built<"xml_element">;
  /**
   * Builds a `xml_expression`.
   *
   * ```text
   * (xml_element | xml_comment | xml_cdata | xml_processing_instruction)…
   * ```
   *
   * Required: `children`.
   */
  xmlExpression(
    input:
      | Input.XmlExpression
      | (
          | Child<"xml_cdata" | "xml_comment" | "xml_element" | "xml_processing_instruction">
          | Leaf
          | string
        )[],
  ): Built<"xml_expression">;
  /**
   * Builds a `xml_pattern`.
   *
   * ```text
   * < ‹name› [xml_attribute…] (/> | > [(xml_text | { ((identifier | operator_identifier) | stable_identifier | interpolated_string_expression |…
   * ```
   *
   * Required: `name`.
   * Optional: `children`.
   */
  xmlPattern(input: Input.XmlPattern): Built<"xml_pattern">;
  /** A `block_comment`, from its text. */
  blockComment(text?: string): Built<"block_comment">;
  /**
   * A `capture_variable`, from its text.
   *
   * ```text
   * ^
   * ```
   */
  captureVariable(text?: string): Built<"capture_variable">;
  /**
   * A `character_literal`, from its text.
   *
   * ```text
   * ' [\ ‹text› | ‹text›] '
   * ```
   */
  characterLiteral(text?: string): Built<"character_literal">;
  /** A `consume_modifier`, from its text. */
  consumeModifier(text?: string): Built<"consume_modifier">;
  /** A `erased_modifier`, from its text. */
  erasedModifier(text?: string): Built<"erased_modifier">;
  /**
   * A `escape_sequence`, from its text.
   *
   * ```text
   * \ ‹text›
   * ```
   */
  escapeSequence(text?: string): Built<"escape_sequence">;
  /**
   * A `floating_point_literal`, from its text.
   *
   * ```text
   * [‹text›] (‹text› [‹text›] [‹text›] | ‹text› ‹text› [‹text›] | ‹text› [‹text›] ‹text›)
   * ```
   */
  floatingPointLiteral(text?: string): Built<"floating_point_literal">;
  /** A `infix_modifier`, from its text. */
  infixModifier(text?: string): Built<"infix_modifier">;
  /** A `inline_modifier`, from its text. */
  inlineModifier(text?: string): Built<"inline_modifier">;
  /**
   * A `integer_literal`, from its text.
   *
   * ```text
   * [‹text›] ‹text› [‹text›]
   * ```
   */
  integerLiteral(text?: string): Built<"integer_literal">;
  /** A `into_modifier`, from its text. */
  intoModifier(text?: string): Built<"into_modifier">;
  /**
   * A `null_literal`, from its text.
   *
   * ```text
   * null
   * ```
   */
  nullLiteral(text?: string): Built<"null_literal">;
  /** A `opaque_modifier`, from its text. */
  opaqueModifier(text?: string): Built<"opaque_modifier">;
  /** A `open_modifier`, from its text. */
  openModifier(text?: string): Built<"open_modifier">;
  /** A `tracked_modifier`, from its text. */
  trackedModifier(text?: string): Built<"tracked_modifier">;
  /** A `transparent_modifier`, from its text. */
  transparentModifier(text?: string): Built<"transparent_modifier">;
  /** A `type_identifier`, from its text. */
  typeIdentifier(text?: string): Built<"type_identifier">;
  /** A `update_modifier`, from its text. */
  updateModifier(text?: string): Built<"update_modifier">;
  /**
   * A `using_directive_key`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  usingDirectiveKey(text?: string): Built<"using_directive_key">;
  /**
   * A `using_directive_value`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  usingDirectiveValue(text?: string): Built<"using_directive_value">;
  /**
   * A `xml_cdata`, from its text.
   *
   * ```text
   * <![CDATA[ [(‹text› | ]… ‹text›)…] []…] ]]>
   * ```
   */
  xmlCdata(text?: string): Built<"xml_cdata">;
  /**
   * A `xml_comment`, from its text.
   *
   * ```text
   * <!-- [(‹text› | -… ‹text›)…] [-…] -->
   * ```
   */
  xmlComment(text?: string): Built<"xml_comment">;
  /**
   * A `xml_name`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  xmlName(text?: string): Built<"xml_name">;
  /**
   * A `xml_processing_instruction`, from its text.
   *
   * ```text
   * <? [(‹text› | ?… ‹text›)…] [?…] ?>
   * ```
   */
  xmlProcessingInstruction(text?: string): Built<"xml_processing_instruction">;
  /**
   * A `xml_string`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  xmlString(text?: string): Built<"xml_string">;
  /**
   * A `xml_text`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  xmlText(text?: string): Built<"xml_text">;
}
