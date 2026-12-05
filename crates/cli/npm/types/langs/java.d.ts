// Auto-generated from tree-sitter-java
/* eslint-disable */
/* prettier-ignore */
type javaTypes = {"_literal":{"type":"_literal","named":true,"subtypes":[{"type":"binary_integer_literal","named":true},{"type":"character_literal","named":true},{"type":"decimal_floating_point_literal","named":true},{"type":"decimal_integer_literal","named":true},{"type":"false","named":true},{"type":"hex_floating_point_literal","named":true},{"type":"hex_integer_literal","named":true},{"type":"null_literal","named":true},{"type":"octal_integer_literal","named":true},{"type":"string_literal","named":true},{"type":"true","named":true}]},"_simple_type":{"type":"_simple_type","named":true,"subtypes":[{"type":"boolean_type","named":true},{"type":"floating_point_type","named":true},{"type":"generic_type","named":true},{"type":"integral_type","named":true},{"type":"scoped_type_identifier","named":true},{"type":"type_identifier","named":true},{"type":"void_type","named":true}]},"_type":{"type":"_type","named":true,"subtypes":[{"type":"_unannotated_type","named":true},{"type":"annotated_type","named":true}]},"_unannotated_type":{"type":"_unannotated_type","named":true,"subtypes":[{"type":"_simple_type","named":true},{"type":"array_type","named":true}]},"comment":{"type":"comment","named":true,"subtypes":[{"type":"block_comment","named":true},{"type":"line_comment","named":true}]},"declaration":{"type":"declaration","named":true,"subtypes":[{"type":"annotation_type_declaration","named":true},{"type":"class_declaration","named":true},{"type":"enum_declaration","named":true},{"type":"import_declaration","named":true},{"type":"interface_declaration","named":true},{"type":"module_declaration","named":true},{"type":"package_declaration","named":true},{"type":"record_declaration","named":true}]},"expression":{"type":"expression","named":true,"subtypes":[{"type":"assignment_expression","named":true},{"type":"binary_expression","named":true},{"type":"cast_expression","named":true},{"type":"instanceof_expression","named":true},{"type":"lambda_expression","named":true},{"type":"primary_expression","named":true},{"type":"switch_expression","named":true},{"type":"ternary_expression","named":true},{"type":"unary_expression","named":true},{"type":"update_expression","named":true}]},"module_directive":{"type":"module_directive","named":true,"subtypes":[{"type":"exports_module_directive","named":true},{"type":"opens_module_directive","named":true},{"type":"provides_module_directive","named":true},{"type":"requires_module_directive","named":true},{"type":"uses_module_directive","named":true}]},"primary_expression":{"type":"primary_expression","named":true,"subtypes":[{"type":"_literal","named":true},{"type":"array_access","named":true},{"type":"array_creation_expression","named":true},{"type":"class_literal","named":true},{"type":"field_access","named":true},{"type":"identifier","named":true},{"type":"method_invocation","named":true},{"type":"method_reference","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"template_expression","named":true},{"type":"this","named":true}]},"statement":{"type":"statement","named":true,"subtypes":[{"type":"assert_statement","named":true},{"type":"block","named":true},{"type":"break_statement","named":true},{"type":"continue_statement","named":true},{"type":"declaration","named":true},{"type":"do_statement","named":true},{"type":"enhanced_for_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_statement","named":true},{"type":"if_statement","named":true},{"type":"labeled_statement","named":true},{"type":"local_variable_declaration","named":true},{"type":"return_statement","named":true},{"type":"switch_expression","named":true},{"type":"synchronized_statement","named":true},{"type":"throw_statement","named":true},{"type":"try_statement","named":true},{"type":"try_with_resources_statement","named":true},{"type":"while_statement","named":true},{"type":"yield_statement","named":true}]},"annotated_type":{"type":"annotated_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_unannotated_type","named":true},{"type":"annotation","named":true},{"type":"marker_annotation","named":true}]}},"annotation":{"type":"annotation","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"annotation_argument_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}}},"annotation_argument_list":{"type":"annotation_argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"element_value_array_initializer","named":true},{"type":"element_value_pair","named":true},{"type":"expression","named":true},{"type":"marker_annotation","named":true}]}},"annotation_type_body":{"type":"annotation_type_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotation_type_declaration","named":true},{"type":"annotation_type_element_declaration","named":true},{"type":"class_declaration","named":true},{"type":"constant_declaration","named":true},{"type":"enum_declaration","named":true},{"type":"interface_declaration","named":true}]}},"annotation_type_declaration":{"type":"annotation_type_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"annotation_type_body","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"annotation_type_element_declaration":{"type":"annotation_type_element_declaration","named":true,"fields":{"dimensions":{"multiple":false,"required":false,"types":[{"type":"dimensions","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_unannotated_type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"annotation","named":true},{"type":"element_value_array_initializer","named":true},{"type":"expression","named":true},{"type":"marker_annotation","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"argument_list":{"type":"argument_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}},"array_access":{"type":"array_access","named":true,"fields":{"array":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]},"index":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"array_creation_expression":{"type":"array_creation_expression","named":true,"fields":{"dimensions":{"multiple":true,"required":true,"types":[{"type":"dimensions","named":true},{"type":"dimensions_expr","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_simple_type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"array_initializer","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"marker_annotation","named":true}]}},"array_initializer":{"type":"array_initializer","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"array_initializer","named":true},{"type":"expression","named":true}]}},"array_type":{"type":"array_type","named":true,"fields":{"dimensions":{"multiple":false,"required":true,"types":[{"type":"dimensions","named":true}]},"element":{"multiple":false,"required":true,"types":[{"type":"_unannotated_type","named":true}]}}},"assert_statement":{"type":"assert_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"assignment_expression":{"type":"assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"array_access","named":true},{"type":"field_access","named":true},{"type":"identifier","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"asterisk":{"type":"asterisk","named":true,"fields":{}},"binary_expression":{"type":"binary_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"block":{"type":"block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}},"break_statement":{"type":"break_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"cast_expression":{"type":"cast_expression","named":true,"fields":{"type":{"multiple":true,"required":true,"types":[{"type":"_type","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"catch_clause":{"type":"catch_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"catch_formal_parameter","named":true}]}},"catch_formal_parameter":{"type":"catch_formal_parameter","named":true,"fields":{"dimensions":{"multiple":false,"required":false,"types":[{"type":"dimensions","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"underscore_pattern","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"catch_type","named":true},{"type":"modifiers","named":true}]}},"catch_type":{"type":"catch_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_unannotated_type","named":true}]}},"class_body":{"type":"class_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotation_type_declaration","named":true},{"type":"block","named":true},{"type":"class_declaration","named":true},{"type":"compact_constructor_declaration","named":true},{"type":"constructor_declaration","named":true},{"type":"enum_declaration","named":true},{"type":"field_declaration","named":true},{"type":"interface_declaration","named":true},{"type":"method_declaration","named":true},{"type":"record_declaration","named":true},{"type":"static_initializer","named":true}]}},"class_declaration":{"type":"class_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"class_body","named":true}]},"interfaces":{"multiple":false,"required":false,"types":[{"type":"super_interfaces","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"permits":{"multiple":false,"required":false,"types":[{"type":"permits","named":true}]},"superclass":{"multiple":false,"required":false,"types":[{"type":"superclass","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"class_literal":{"type":"class_literal","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_unannotated_type","named":true}]}},"compact_constructor_declaration":{"type":"compact_constructor_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"constant_declaration":{"type":"constant_declaration","named":true,"fields":{"declarator":{"multiple":true,"required":true,"types":[{"type":"variable_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_unannotated_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"constructor_body":{"type":"constructor_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"explicit_constructor_invocation","named":true},{"type":"statement","named":true}]}},"constructor_declaration":{"type":"constructor_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"constructor_body","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"modifiers","named":true},{"type":"throws","named":true}]}},"continue_statement":{"type":"continue_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]}},"dimensions":{"type":"dimensions","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"marker_annotation","named":true}]}},"dimensions_expr":{"type":"dimensions_expr","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotation","named":true},{"type":"expression","named":true},{"type":"marker_annotation","named":true}]}},"do_statement":{"type":"do_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"element_value_array_initializer":{"type":"element_value_array_initializer","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"element_value_array_initializer","named":true},{"type":"expression","named":true},{"type":"marker_annotation","named":true}]}},"element_value_pair":{"type":"element_value_pair","named":true,"fields":{"key":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"annotation","named":true},{"type":"element_value_array_initializer","named":true},{"type":"expression","named":true},{"type":"marker_annotation","named":true}]}}},"enhanced_for_statement":{"type":"enhanced_for_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"dimensions":{"multiple":false,"required":false,"types":[{"type":"dimensions","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"underscore_pattern","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_unannotated_type","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"enum_body":{"type":"enum_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"enum_body_declarations","named":true},{"type":"enum_constant","named":true}]}},"enum_body_declarations":{"type":"enum_body_declarations","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotation_type_declaration","named":true},{"type":"block","named":true},{"type":"class_declaration","named":true},{"type":"compact_constructor_declaration","named":true},{"type":"constructor_declaration","named":true},{"type":"enum_declaration","named":true},{"type":"field_declaration","named":true},{"type":"interface_declaration","named":true},{"type":"method_declaration","named":true},{"type":"record_declaration","named":true},{"type":"static_initializer","named":true}]}},"enum_constant":{"type":"enum_constant","named":true,"fields":{"arguments":{"multiple":false,"required":false,"types":[{"type":"argument_list","named":true}]},"body":{"multiple":false,"required":false,"types":[{"type":"class_body","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"enum_declaration":{"type":"enum_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"enum_body","named":true}]},"interfaces":{"multiple":false,"required":false,"types":[{"type":"super_interfaces","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"explicit_constructor_invocation":{"type":"explicit_constructor_invocation","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]},"constructor":{"multiple":false,"required":true,"types":[{"type":"super","named":true},{"type":"this","named":true}]},"object":{"multiple":false,"required":false,"types":[{"type":"primary_expression","named":true}]},"type_arguments":{"multiple":false,"required":false,"types":[{"type":"type_arguments","named":true}]}}},"exports_module_directive":{"type":"exports_module_directive","named":true,"fields":{"modules":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]},"package":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"extends_interfaces":{"type":"extends_interfaces","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type_list","named":true}]}},"field_access":{"type":"field_access","named":true,"fields":{"field":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"this","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true},{"type":"super","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"super","named":true}]}},"field_declaration":{"type":"field_declaration","named":true,"fields":{"declarator":{"multiple":true,"required":true,"types":[{"type":"variable_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_unannotated_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"finally_clause":{"type":"finally_clause","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"floating_point_type":{"type":"floating_point_type","named":true,"fields":{}},"for_statement":{"type":"for_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"init":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"local_variable_declaration","named":true}]},"update":{"multiple":true,"required":false,"types":[{"type":"expression","named":true}]}}},"formal_parameter":{"type":"formal_parameter","named":true,"fields":{"dimensions":{"multiple":false,"required":false,"types":[{"type":"dimensions","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"underscore_pattern","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_unannotated_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"formal_parameters":{"type":"formal_parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"formal_parameter","named":true},{"type":"receiver_parameter","named":true},{"type":"spread_parameter","named":true}]}},"generic_type":{"type":"generic_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"scoped_type_identifier","named":true},{"type":"type_arguments","named":true},{"type":"type_identifier","named":true}]}},"guard":{"type":"guard","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"if_statement":{"type":"if_statement","named":true,"fields":{"alternative":{"multiple":false,"required":false,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]}}},"import_declaration":{"type":"import_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"asterisk","named":true},{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}},"inferred_parameters":{"type":"inferred_parameters","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true}]}},"instanceof_expression":{"type":"instanceof_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true}]},"pattern":{"multiple":false,"required":false,"types":[{"type":"record_pattern","named":true}]},"right":{"multiple":false,"required":false,"types":[{"type":"_type","named":true}]}}},"integral_type":{"type":"integral_type","named":true,"fields":{}},"interface_body":{"type":"interface_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotation_type_declaration","named":true},{"type":"class_declaration","named":true},{"type":"constant_declaration","named":true},{"type":"enum_declaration","named":true},{"type":"interface_declaration","named":true},{"type":"method_declaration","named":true},{"type":"record_declaration","named":true}]}},"interface_declaration":{"type":"interface_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"interface_body","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"permits":{"multiple":false,"required":false,"types":[{"type":"permits","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"extends_interfaces","named":true},{"type":"modifiers","named":true}]}},"labeled_statement":{"type":"labeled_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"identifier","named":true},{"type":"statement","named":true}]}},"lambda_expression":{"type":"lambda_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true},{"type":"expression","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true},{"type":"identifier","named":true},{"type":"inferred_parameters","named":true}]}}},"local_variable_declaration":{"type":"local_variable_declaration","named":true,"fields":{"declarator":{"multiple":true,"required":true,"types":[{"type":"variable_declarator","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_unannotated_type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"marker_annotation":{"type":"marker_annotation","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}}},"method_declaration":{"type":"method_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"block","named":true}]},"dimensions":{"multiple":false,"required":false,"types":[{"type":"dimensions","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_unannotated_type","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"marker_annotation","named":true},{"type":"modifiers","named":true},{"type":"throws","named":true}]}},"method_invocation":{"type":"method_invocation","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"object":{"multiple":false,"required":false,"types":[{"type":"primary_expression","named":true},{"type":"super","named":true}]},"type_arguments":{"multiple":false,"required":false,"types":[{"type":"type_arguments","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"super","named":true}]}},"method_reference":{"type":"method_reference","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true},{"type":"primary_expression","named":true},{"type":"super","named":true},{"type":"type_arguments","named":true}]}},"modifiers":{"type":"modifiers","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"marker_annotation","named":true}]}},"module_body":{"type":"module_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"module_directive","named":true}]}},"module_declaration":{"type":"module_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"module_body","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"marker_annotation","named":true}]}},"multiline_string_fragment":{"type":"multiline_string_fragment","named":true,"fields":{}},"object_creation_expression":{"type":"object_creation_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"argument_list","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"_simple_type","named":true}]},"type_arguments":{"multiple":false,"required":false,"types":[{"type":"type_arguments","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"annotation","named":true},{"type":"class_body","named":true},{"type":"marker_annotation","named":true},{"type":"primary_expression","named":true}]}},"opens_module_directive":{"type":"opens_module_directive","named":true,"fields":{"modules":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]},"package":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}}},"package_declaration":{"type":"package_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotation","named":true},{"type":"identifier","named":true},{"type":"marker_annotation","named":true},{"type":"scoped_identifier","named":true}]}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"pattern":{"type":"pattern","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"record_pattern","named":true},{"type":"type_pattern","named":true}]}},"permits":{"type":"permits","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type_list","named":true}]}},"program":{"type":"program","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"method_declaration","named":true},{"type":"statement","named":true}]}},"provides_module_directive":{"type":"provides_module_directive","named":true,"fields":{"provided":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]},"provider":{"multiple":true,"required":false,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}},"receiver_parameter":{"type":"receiver_parameter","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_unannotated_type","named":true},{"type":"annotation","named":true},{"type":"identifier","named":true},{"type":"marker_annotation","named":true},{"type":"this","named":true}]}},"record_declaration":{"type":"record_declaration","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"class_body","named":true}]},"interfaces":{"multiple":false,"required":false,"types":[{"type":"super_interfaces","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"type_parameters":{"multiple":false,"required":false,"types":[{"type":"type_parameters","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"modifiers","named":true}]}},"record_pattern":{"type":"record_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"generic_type","named":true},{"type":"identifier","named":true},{"type":"record_pattern_body","named":true}]}},"record_pattern_body":{"type":"record_pattern_body","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"record_pattern","named":true},{"type":"record_pattern_component","named":true}]}},"record_pattern_component":{"type":"record_pattern_component","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_unannotated_type","named":true},{"type":"identifier","named":true},{"type":"underscore_pattern","named":true}]}},"requires_modifier":{"type":"requires_modifier","named":true,"fields":{}},"requires_module_directive":{"type":"requires_module_directive","named":true,"fields":{"modifiers":{"multiple":true,"required":false,"types":[{"type":"requires_modifier","named":true}]},"module":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}}},"resource":{"type":"resource","named":true,"fields":{"dimensions":{"multiple":false,"required":false,"types":[{"type":"dimensions","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"identifier","named":true},{"type":"underscore_pattern","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"_unannotated_type","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"field_access","named":true},{"type":"identifier","named":true},{"type":"modifiers","named":true}]}},"resource_specification":{"type":"resource_specification","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"resource","named":true}]}},"return_statement":{"type":"return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"scoped_identifier":{"type":"scoped_identifier","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true}]},"scope":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}}},"scoped_type_identifier":{"type":"scoped_type_identifier","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotation","named":true},{"type":"generic_type","named":true},{"type":"marker_annotation","named":true},{"type":"scoped_type_identifier","named":true},{"type":"type_identifier","named":true}]}},"spread_parameter":{"type":"spread_parameter","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_unannotated_type","named":true},{"type":"modifiers","named":true},{"type":"variable_declarator","named":true}]}},"static_initializer":{"type":"static_initializer","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"string_interpolation":{"type":"string_interpolation","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"string_literal":{"type":"string_literal","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"multiline_string_fragment","named":true},{"type":"string_fragment","named":true},{"type":"string_interpolation","named":true}]}},"super_interfaces":{"type":"super_interfaces","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"type_list","named":true}]}},"superclass":{"type":"superclass","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"_type","named":true}]}},"switch_block":{"type":"switch_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"switch_block_statement_group","named":true},{"type":"switch_rule","named":true}]}},"switch_block_statement_group":{"type":"switch_block_statement_group","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"statement","named":true},{"type":"switch_label","named":true}]}},"switch_expression":{"type":"switch_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"switch_block","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"switch_label":{"type":"switch_label","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"expression","named":true},{"type":"guard","named":true},{"type":"pattern","named":true}]}},"switch_rule":{"type":"switch_rule","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"block","named":true},{"type":"expression_statement","named":true},{"type":"switch_label","named":true},{"type":"throw_statement","named":true}]}},"synchronized_statement":{"type":"synchronized_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}},"template_expression":{"type":"template_expression","named":true,"fields":{"template_argument":{"multiple":false,"required":true,"types":[{"type":"string_literal","named":true}]},"template_processor":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]}}},"ternary_expression":{"type":"ternary_expression","named":true,"fields":{"alternative":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"consequence":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"throw_statement":{"type":"throw_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"throws":{"type":"throws","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true}]}},"try_statement":{"type":"try_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"catch_clause","named":true},{"type":"finally_clause","named":true}]}},"try_with_resources_statement":{"type":"try_with_resources_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"block","named":true}]},"resources":{"multiple":false,"required":true,"types":[{"type":"resource_specification","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"catch_clause","named":true},{"type":"finally_clause","named":true}]}},"type_arguments":{"type":"type_arguments","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_type","named":true},{"type":"wildcard","named":true}]}},"type_bound":{"type":"type_bound","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true}]}},"type_list":{"type":"type_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_type","named":true}]}},"type_parameter":{"type":"type_parameter","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"annotation","named":true},{"type":"marker_annotation","named":true},{"type":"type_bound","named":true},{"type":"type_identifier","named":true}]}},"type_parameters":{"type":"type_parameters","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"type_parameter","named":true}]}},"type_pattern":{"type":"type_pattern","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"_unannotated_type","named":true},{"type":"identifier","named":true}]}},"unary_expression":{"type":"unary_expression","named":true,"fields":{"operand":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"update_expression":{"type":"update_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"uses_module_directive":{"type":"uses_module_directive","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"scoped_identifier","named":true}]}}},"variable_declarator":{"type":"variable_declarator","named":true,"fields":{"dimensions":{"multiple":false,"required":false,"types":[{"type":"dimensions","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"identifier","named":true},{"type":"underscore_pattern","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"array_initializer","named":true},{"type":"expression","named":true}]}}},"while_statement":{"type":"while_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"wildcard":{"type":"wildcard","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"_type","named":true},{"type":"annotation","named":true},{"type":"marker_annotation","named":true},{"type":"super","named":true}]}},"yield_statement":{"type":"yield_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"binary_integer_literal":{"type":"binary_integer_literal","named":true},"block_comment":{"type":"block_comment","named":true},"boolean_type":{"type":"boolean_type","named":true},"character_literal":{"type":"character_literal","named":true},"decimal_floating_point_literal":{"type":"decimal_floating_point_literal","named":true},"decimal_integer_literal":{"type":"decimal_integer_literal","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"false":{"type":"false","named":true},"hex_floating_point_literal":{"type":"hex_floating_point_literal","named":true},"hex_integer_literal":{"type":"hex_integer_literal","named":true},"identifier":{"type":"identifier","named":true},"line_comment":{"type":"line_comment","named":true},"null_literal":{"type":"null_literal","named":true},"octal_integer_literal":{"type":"octal_integer_literal","named":true},"string_fragment":{"type":"string_fragment","named":true},"super":{"type":"super","named":true},"this":{"type":"this","named":true},"true":{"type":"true","named":true},"type_identifier":{"type":"type_identifier","named":true},"underscore_pattern":{"type":"underscore_pattern","named":true},"void_type":{"type":"void_type","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = javaTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "asterisk"
  | "floating_point_type"
  | "integral_type"
  | "multiline_string_fragment"
  | "requires_modifier"
  | "binary_integer_literal"
  | "block_comment"
  | "boolean_type"
  | "character_literal"
  | "decimal_floating_point_literal"
  | "decimal_integer_literal"
  | "escape_sequence"
  | "false"
  | "hex_floating_point_literal"
  | "hex_integer_literal"
  | "identifier"
  | "line_comment"
  | "null_literal"
  | "octal_integer_literal"
  | "string_fragment"
  | "super"
  | "this"
  | "true"
  | "type_identifier"
  | "underscore_pattern"
  | "void_type"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `_literal`: `binary_integer_literal`, `character_literal`, `decimal_floating_point_literal`, `decimal_integer_literal`, `false`, `hex_floating_point_literal`, … */
  export type Literal =
    | "binary_integer_literal"
    | "character_literal"
    | "decimal_floating_point_literal"
    | "decimal_integer_literal"
    | "false"
    | "hex_floating_point_literal"
    | "hex_integer_literal"
    | "null_literal"
    | "octal_integer_literal"
    | "string_literal"
    | "true";
  /** `_simple_type`: `boolean_type`, `floating_point_type`, `generic_type`, `integral_type`, `scoped_type_identifier`, `type_identifier`, … */
  export type SimpleType =
    | "boolean_type"
    | "floating_point_type"
    | "generic_type"
    | "integral_type"
    | "scoped_type_identifier"
    | "type_identifier"
    | "void_type";
  /** `_type`: `boolean_type`, `floating_point_type`, `generic_type`, `integral_type`, `scoped_type_identifier`, `type_identifier`, … */
  export type Type = Kind.UnannotatedType | "annotated_type";
  /** `_unannotated_type`: `boolean_type`, `floating_point_type`, `generic_type`, `integral_type`, `scoped_type_identifier`, `type_identifier`, … */
  export type UnannotatedType = Kind.SimpleType | "array_type";
  /** `declaration`: `annotation_type_declaration`, `class_declaration`, `enum_declaration`, `import_declaration`, `interface_declaration`, `module_declaration`, … */
  export type Declaration =
    | "annotation_type_declaration"
    | "class_declaration"
    | "enum_declaration"
    | "import_declaration"
    | "interface_declaration"
    | "module_declaration"
    | "package_declaration"
    | "record_declaration";
  /** `expression`: `assignment_expression`, `binary_expression`, `cast_expression`, `instanceof_expression`, `lambda_expression`, `binary_integer_literal`, … */
  export type Expression =
    | "assignment_expression"
    | "binary_expression"
    | "cast_expression"
    | "instanceof_expression"
    | "lambda_expression"
    | Kind.PrimaryExpression
    | "switch_expression"
    | "ternary_expression"
    | "unary_expression"
    | "update_expression";
  /** `module_directive`: `exports_module_directive`, `opens_module_directive`, `provides_module_directive`, `requires_module_directive`, `uses_module_directive` */
  export type ModuleDirective =
    | "exports_module_directive"
    | "opens_module_directive"
    | "provides_module_directive"
    | "requires_module_directive"
    | "uses_module_directive";
  /** `primary_expression`: `binary_integer_literal`, `character_literal`, `decimal_floating_point_literal`, `decimal_integer_literal`, `false`, `hex_floating_point_literal`, … */
  export type PrimaryExpression =
    | Kind.Literal
    | "array_access"
    | "array_creation_expression"
    | "class_literal"
    | "field_access"
    | "identifier"
    | "method_invocation"
    | "method_reference"
    | "object_creation_expression"
    | "parenthesized_expression"
    | "template_expression"
    | "this";
  /** `statement`: `assert_statement`, `block`, `break_statement`, `continue_statement`, `annotation_type_declaration`, `class_declaration`, … */
  export type Statement =
    | "assert_statement"
    | "block"
    | "break_statement"
    | "continue_statement"
    | Kind.Declaration
    | "do_statement"
    | "enhanced_for_statement"
    | "expression_statement"
    | "for_statement"
    | "if_statement"
    | "labeled_statement"
    | "local_variable_declaration"
    | "return_statement"
    | "switch_expression"
    | "synchronized_statement"
    | "throw_statement"
    | "try_statement"
    | "try_with_resources_statement"
    | "while_statement"
    | "yield_statement";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.annotatedType()`: a `annotated_type`.
   *
   * ```text
   * (marker_annotation | annotation)…
   * ```
   */
  export interface AnnotatedType {
    /** The children, in order. Each is one of `_unannotated_type`, `annotation`, `marker_annotation` */
    children: (Child<Kind.UnannotatedType | "annotation" | "marker_annotation"> | Leaf | string)[];
  }
  /**
   * The input of `b.annotation()`: a `annotation`.
   *
   * ```text
   * @ ‹name› ‹arguments›
   * ```
   */
  export interface Annotation {
    /** `annotation_argument_list`. Leave it out for an empty `annotation_argument_list`. */
    arguments?: Child<"annotation_argument_list">;
    /** One of `identifier`, `scoped_identifier` */
    name: Child<"identifier" | "scoped_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.annotationArgumentList()`: a `annotation_argument_list`.
   *
   * ```text
   * ( ((expression | element_value_array_initializer | (marker_annotation | annotation)) | [element_value_pair [, element_value_pair…]]) )
   * ```
   */
  export interface AnnotationArgumentList {
    /** The children, in order. Each is one of `annotation`, `element_value_array_initializer`, `element_value_pair`, `expression`, `marker_annotation` */
    children?: (
      | Child<
          | "annotation"
          | "element_value_array_initializer"
          | "element_value_pair"
          | Kind.Expression
          | "marker_annotation"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.annotationTypeBody()`: a `annotation_type_body`.
   *
   * ```text
   * { [(annotation_type_element_declaration | constant_declaration | class_declaration | interface_declaration | enum_declaration | annotation_…
   * ```
   */
  export interface AnnotationTypeBody {
    /** The children, in order. Each is one of `annotation_type_declaration`, `annotation_type_element_declaration`, `class_declaration`, `constant_declaration`, `enum_declaration`, `interface_declaration` */
    children?: Child<
      | "annotation_type_declaration"
      | "annotation_type_element_declaration"
      | "class_declaration"
      | "constant_declaration"
      | "enum_declaration"
      | "interface_declaration"
    >[];
  }
  /**
   * The input of `b.annotationTypeDeclaration()`: a `annotation_type_declaration`.
   *
   * ```text
   * [modifiers] @interface ‹name› ‹body›
   * ```
   */
  export interface AnnotationTypeDeclaration {
    /** `annotation_type_body`. Leave it out for an empty `annotation_type_body`. */
    body?: Child<"annotation_type_body">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.annotationTypeElementDeclaration()`: a `annotation_type_element_declaration`.
   *
   * ```text
   * [modifiers] ‹type› ‹name› ( ) [‹dimensions›] [default ‹value›] ;
   * ```
   */
  export interface AnnotationTypeElementDeclaration {
    /** `dimensions` */
    dimensions?: Child<"dimensions">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `_unannotated_type` */
    type: Child<Kind.UnannotatedType> | Leaf | string;
    /** One of `annotation`, `element_value_array_initializer`, `expression`, `marker_annotation`. Leave it out for an empty `element_value_array_initializer`. */
    value?:
      | Child<
          "annotation" | "element_value_array_initializer" | Kind.Expression | "marker_annotation"
        >
      | Leaf
      | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.argumentList()`: a `argument_list`.
   *
   * ```text
   * ( [expression [, expression…]] )
   * ```
   */
  export interface ArgumentList {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.arrayAccess()`: a `array_access`.
   *
   * ```text
   * ‹array› [ ‹index› ]
   * ```
   */
  export interface ArrayAccess {
    /** `primary_expression` */
    array: Child<Kind.PrimaryExpression> | Leaf | string;
    /** `expression` */
    index: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.arrayCreationExpression()`: a `array_creation_expression`.
   *
   * ```text
   * new [(marker_annotation | annotation)…] ‹type› (‹dimensions› [‹dimensions›] | ‹dimensions› ‹value›)
   * ```
   */
  export interface ArrayCreationExpression {
    /** One of `dimensions`, `dimensions_expr` */
    dimensions: Many<Child<"dimensions" | "dimensions_expr">>;
    /** `_simple_type` */
    type: Child<Kind.SimpleType> | Leaf | string;
    /** `array_initializer`. Leave it out for an empty `array_initializer`. */
    value?: Child<"array_initializer">;
    /** The children, in order. Each is one of `annotation`, `marker_annotation` */
    children?: Child<"annotation" | "marker_annotation">[];
  }
  /**
   * The input of `b.arrayInitializer()`: a `array_initializer`.
   *
   * ```text
   * { [(expression | array_initializer) [, (expression | array_initializer)…]] [,] }
   * ```
   */
  export interface ArrayInitializer {
    /** The children, in order. Each is one of `array_initializer`, `expression` */
    children?: (Child<"array_initializer" | Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.arrayType()`: a `array_type`.
   *
   * ```text
   * ‹element› ‹dimensions›
   * ```
   */
  export interface ArrayType {
    /** `dimensions` */
    dimensions: Child<"dimensions">;
    /** `_unannotated_type` */
    element: Child<Kind.UnannotatedType> | Leaf | string;
  }
  /**
   * The input of `b.assertStatement()`: a `assert_statement`.
   *
   * ```text
   * (assert expression ; | assert expression : expression ;)
   * ```
   */
  export interface AssertStatement {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
    /** Prints the `assert` keyword. */
    assert?: boolean;
  }
  /**
   * The input of `b.assignmentExpression()`: a `assignment_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface AssignmentExpression {
    /** One of `array_access`, `field_access`, `identifier` */
    left: Child<"array_access" | "field_access" | "identifier"> | Leaf | string;
    /** `%=`, `&=`, `*=`, `+=`, `-=`, `/=`, … */
    operator: "%=" | "&=" | "*=" | "+=" | "-=" | "/=" | "<<=" | "=" | ">>=" | ">>>=" | "^=" | "|=";
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.binaryExpression()`: a `binary_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface BinaryExpression {
    /** `expression` */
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
      | ">>>"
      | "^"
      | "|"
      | "||";
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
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
    children?: Child<Kind.Statement>[];
  }
  /**
   * The input of `b.breakStatement()`: a `break_statement`.
   *
   * ```text
   * break [identifier] ;
   * ```
   */
  export interface BreakStatement {
    /** The children, in order. Each is `identifier` */
    children?: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.castExpression()`: a `cast_expression`.
   *
   * ```text
   * (( ‹type› ) ‹value› | ( ‹type› [& ‹type›…] ) ‹value›)
   * ```
   */
  export interface CastExpression {
    /** `_type` */
    type: Many<Child<Kind.Type> | Leaf | string>;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.catchClause()`: a `catch_clause`.
   *
   * ```text
   * catch ( catch_formal_parameter ) ‹body›
   * ```
   */
  export interface CatchClause {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** The children, in order. Each is `catch_formal_parameter` */
    children: Child<"catch_formal_parameter">[];
  }
  /**
   * The input of `b.catchFormalParameter()`: a `catch_formal_parameter`.
   *
   * ```text
   * [modifiers] catch_type ‹name› [‹dimensions›]
   * ```
   */
  export interface CatchFormalParameter {
    /** `dimensions` */
    dimensions?: Child<"dimensions">;
    /** One of `identifier`, `underscore_pattern` */
    name: Child<"identifier" | "underscore_pattern"> | Leaf | string;
    /** The children, in order. Each is one of `catch_type`, `modifiers` */
    children: Child<"catch_type" | "modifiers">[];
  }
  /**
   * The input of `b.catchType()`: a `catch_type`.
   *
   * ```text
   * [|…]
   * ```
   */
  export interface CatchType {
    /** The children, in order. Each is `_unannotated_type` */
    children: (Child<Kind.UnannotatedType> | Leaf | string)[];
  }
  /**
   * The input of `b.classBody()`: a `class_body`.
   *
   * ```text
   * { [(field_declaration | record_declaration | method_declaration | compact_constructor_declaration | class_declaration | interface_declarati…
   * ```
   */
  export interface ClassBody {
    /** The children, in order. Each is one of `annotation_type_declaration`, `block`, `class_declaration`, `compact_constructor_declaration`, `constructor_declaration`, `enum_declaration`, … */
    children?: Child<
      | "annotation_type_declaration"
      | "block"
      | "class_declaration"
      | "compact_constructor_declaration"
      | "constructor_declaration"
      | "enum_declaration"
      | "field_declaration"
      | "interface_declaration"
      | "method_declaration"
      | "record_declaration"
      | "static_initializer"
    >[];
  }
  /**
   * The input of `b.classDeclaration()`: a `class_declaration`.
   *
   * ```text
   * [modifiers] class ‹name› [‹typeParameters›] [‹superclass›] [‹interfaces›] [‹permits›] ‹body›
   * ```
   */
  export interface ClassDeclaration {
    /** `class_body`. Leave it out for an empty `class_body`. */
    body?: Child<"class_body">;
    /** `super_interfaces` */
    interfaces?: Child<"super_interfaces">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `permits` */
    permits?: Child<"permits">;
    /** `superclass` */
    superclass?: Child<"superclass">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.classLiteral()`: a `class_literal`.
   *
   * ```text
   * . class
   * ```
   */
  export interface ClassLiteral {
    /** The children, in order. Each is `_unannotated_type` */
    children: (Child<Kind.UnannotatedType> | Leaf | string)[];
  }
  /**
   * The input of `b.compactConstructorDeclaration()`: a `compact_constructor_declaration`.
   *
   * ```text
   * [modifiers] ‹name› ‹body›
   * ```
   */
  export interface CompactConstructorDeclaration {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.constantDeclaration()`: a `constant_declaration`.
   *
   * ```text
   * [modifiers] ‹type› ‹declarator› [, ‹declarator›…] ;
   * ```
   */
  export interface ConstantDeclaration {
    /** `variable_declarator` */
    declarator: Many<Child<"variable_declarator">>;
    /** `_unannotated_type` */
    type: Child<Kind.UnannotatedType> | Leaf | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.constructorBody()`: a `constructor_body`.
   *
   * ```text
   * { [explicit_constructor_invocation] [statement…] }
   * ```
   */
  export interface ConstructorBody {
    /** The children, in order. Each is one of `explicit_constructor_invocation`, `statement` */
    children?: Child<"explicit_constructor_invocation" | Kind.Statement>[];
  }
  /**
   * The input of `b.constructorDeclaration()`: a `constructor_declaration`.
   *
   * ```text
   * [modifiers] [‹typeParameters›] ‹name› ‹parameters› [throws] ‹body›
   * ```
   */
  export interface ConstructorDeclaration {
    /** `constructor_body`. Leave it out for an empty `constructor_body`. */
    body?: Child<"constructor_body">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `modifiers`, `throws` */
    children?: Child<"modifiers" | "throws">[];
  }
  /**
   * The input of `b.continueStatement()`: a `continue_statement`.
   *
   * ```text
   * continue [identifier] ;
   * ```
   */
  export interface ContinueStatement {
    /** The children, in order. Each is `identifier` */
    children?: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.dimensions()`: a `dimensions`.
   *
   * ```text
   * [(marker_annotation | annotation)…] [ ]…
   * ```
   */
  export interface Dimensions {
    /** The children, in order. Each is one of `annotation`, `marker_annotation` */
    children?: Child<"annotation" | "marker_annotation">[];
  }
  /**
   * The input of `b.dimensionsExpr()`: a `dimensions_expr`.
   *
   * ```text
   * [(marker_annotation | annotation)…] [ expression ]
   * ```
   */
  export interface DimensionsExpr {
    /** The children, in order. Each is one of `annotation`, `expression`, `marker_annotation` */
    children: (Child<"annotation" | Kind.Expression | "marker_annotation"> | Leaf | string)[];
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
    body: Child<Kind.Statement>;
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.elementValueArrayInitializer()`: a `element_value_array_initializer`.
   *
   * ```text
   * { [(expression | element_value_array_initializer | (marker_annotation | annotation)) [, (expression | element_value_array_initializer | (ma…
   * ```
   */
  export interface ElementValueArrayInitializer {
    /** The children, in order. Each is one of `annotation`, `element_value_array_initializer`, `expression`, `marker_annotation` */
    children?: (
      | Child<
          "annotation" | "element_value_array_initializer" | Kind.Expression | "marker_annotation"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.elementValuePair()`: a `element_value_pair`.
   *
   * ```text
   * ‹key› = ‹value›
   * ```
   */
  export interface ElementValuePair {
    /** `identifier` */
    key: Child<"identifier"> | Leaf | string;
    /** One of `annotation`, `element_value_array_initializer`, `expression`, `marker_annotation`. Leave it out for an empty `element_value_array_initializer`. */
    value?:
      | Child<
          "annotation" | "element_value_array_initializer" | Kind.Expression | "marker_annotation"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.enhancedForStatement()`: a `enhanced_for_statement`.
   *
   * ```text
   * for ( [modifiers] ‹type› ‹name› [‹dimensions›] : ‹value› ) ‹body›
   * ```
   */
  export interface EnhancedForStatement {
    /** `statement` */
    body: Child<Kind.Statement>;
    /** `dimensions` */
    dimensions?: Child<"dimensions">;
    /** One of `identifier`, `underscore_pattern` */
    name: Child<"identifier" | "underscore_pattern"> | Leaf | string;
    /** `_unannotated_type` */
    type: Child<Kind.UnannotatedType> | Leaf | string;
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.enumBody()`: a `enum_body`.
   *
   * ```text
   * { [enum_constant [, enum_constant…]] [,] [enum_body_declarations] }
   * ```
   */
  export interface EnumBody {
    /** The children, in order. Each is one of `enum_body_declarations`, `enum_constant` */
    children?: Child<"enum_body_declarations" | "enum_constant">[];
  }
  /**
   * The input of `b.enumBodyDeclarations()`: a `enum_body_declarations`.
   *
   * ```text
   * ; [(field_declaration | record_declaration | method_declaration | compact_constructor_declaration | class_declaration | interface_declarati…
   * ```
   */
  export interface EnumBodyDeclarations {
    /** The children, in order. Each is one of `annotation_type_declaration`, `block`, `class_declaration`, `compact_constructor_declaration`, `constructor_declaration`, `enum_declaration`, … */
    children?: Child<
      | "annotation_type_declaration"
      | "block"
      | "class_declaration"
      | "compact_constructor_declaration"
      | "constructor_declaration"
      | "enum_declaration"
      | "field_declaration"
      | "interface_declaration"
      | "method_declaration"
      | "record_declaration"
      | "static_initializer"
    >[];
  }
  /**
   * The input of `b.enumConstant()`: a `enum_constant`.
   *
   * ```text
   * [modifiers] ‹name› [‹arguments›] [‹body›]
   * ```
   */
  export interface EnumConstant {
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list">;
    /** `class_body`. Leave it out for an empty `class_body`. */
    body?: Child<"class_body">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.enumDeclaration()`: a `enum_declaration`.
   *
   * ```text
   * [modifiers] enum ‹name› [‹interfaces›] ‹body›
   * ```
   */
  export interface EnumDeclaration {
    /** `enum_body`. Leave it out for an empty `enum_body`. */
    body?: Child<"enum_body">;
    /** `super_interfaces` */
    interfaces?: Child<"super_interfaces">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.explicitConstructorInvocation()`: a `explicit_constructor_invocation`.
   *
   * ```text
   * ([‹typeArguments›] ‹constructor› | ‹object› . [‹typeArguments›] ‹constructor›) ‹arguments› ;
   * ```
   */
  export interface ExplicitConstructorInvocation {
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list">;
    /** One of `super`, `this` */
    constructor: Child<"super" | "this"> | Leaf | string;
    /** `primary_expression` */
    object?: Child<Kind.PrimaryExpression> | Leaf | string;
    /** `type_arguments`. Leave it out for an empty `type_arguments`. */
    typeArguments?: Child<"type_arguments">;
  }
  /**
   * The input of `b.exportsModuleDirective()`: a `exports_module_directive`.
   *
   * ```text
   * exports ‹package› [to ‹modules› [, ‹modules›…]] ;
   * ```
   */
  export interface ExportsModuleDirective {
    /** One of `identifier`, `scoped_identifier` */
    modules?: Many<Child<"identifier" | "scoped_identifier"> | Leaf | string>;
    /** One of `identifier`, `scoped_identifier` */
    package: Child<"identifier" | "scoped_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.expressionStatement()`: a `expression_statement`.
   *
   * ```text
   * expression ;
   * ```
   */
  export interface ExpressionStatement {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.extendsInterfaces()`: a `extends_interfaces`.
   *
   * ```text
   * extends type_list
   * ```
   */
  export interface ExtendsInterfaces {
    /** The children, in order. Each is `type_list` */
    children: Child<"type_list">[];
  }
  /**
   * The input of `b.fieldAccess()`: a `field_access`.
   *
   * ```text
   * ‹object› [. super] . ‹field›
   * ```
   */
  export interface FieldAccess {
    /** One of `identifier`, `this` */
    field: Child<"identifier" | "this"> | Leaf | string;
    /** One of `primary_expression`, `super` */
    object: Child<Kind.PrimaryExpression | "super"> | Leaf | string;
    /** The children, in order. Each is `super` */
    children?: (Child<"super"> | Leaf | string)[];
  }
  /**
   * The input of `b.fieldDeclaration()`: a `field_declaration`.
   *
   * ```text
   * [modifiers] ‹type› ‹declarator› [, ‹declarator›…] ;
   * ```
   */
  export interface FieldDeclaration {
    /** `variable_declarator` */
    declarator: Many<Child<"variable_declarator">>;
    /** `_unannotated_type` */
    type: Child<Kind.UnannotatedType> | Leaf | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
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
   * The input of `b.forStatement()`: a `for_statement`.
   *
   * ```text
   * for ( (‹init› | [‹init› [, ‹init›…]] ;) [‹condition›] ; [‹update› [, ‹update›…]] ) ‹body›
   * ```
   */
  export interface ForStatement {
    /** `statement` */
    body: Child<Kind.Statement>;
    /** `expression` */
    condition?: Child<Kind.Expression> | Leaf | string;
    /** One of `expression`, `local_variable_declaration` */
    init?: Many<Child<Kind.Expression | "local_variable_declaration"> | Leaf | string>;
    /** `expression` */
    update?: Many<Child<Kind.Expression> | Leaf | string>;
  }
  /**
   * The input of `b.formalParameter()`: a `formal_parameter`.
   *
   * ```text
   * [modifiers] ‹type› ‹name› [‹dimensions›]
   * ```
   */
  export interface FormalParameter {
    /** `dimensions` */
    dimensions?: Child<"dimensions">;
    /** One of `identifier`, `underscore_pattern` */
    name: Child<"identifier" | "underscore_pattern"> | Leaf | string;
    /** `_unannotated_type` */
    type: Child<Kind.UnannotatedType> | Leaf | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.formalParameters()`: a `formal_parameters`.
   *
   * ```text
   * ( (receiver_parameter | [receiver_parameter ,] [(formal_parameter | spread_parameter) [, (formal_parameter | spread_parameter)…]]) )
   * ```
   */
  export interface FormalParameters {
    /** The children, in order. Each is one of `formal_parameter`, `receiver_parameter`, `spread_parameter` */
    children?: Child<"formal_parameter" | "receiver_parameter" | "spread_parameter">[];
  }
  /**
   * The input of `b.genericType()`: a `generic_type`.
   *
   * ```text
   * (type_identifier | scoped_type_identifier) type_arguments
   * ```
   */
  export interface GenericType {
    /** The children, in order. Each is one of `scoped_type_identifier`, `type_arguments`, `type_identifier` */
    children?: (
      | Child<"scoped_type_identifier" | "type_arguments" | "type_identifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.guard()`: a `guard`.
   *
   * ```text
   * when expression
   * ```
   */
  export interface Guard {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.ifStatement()`: a `if_statement`.
   *
   * ```text
   * if ‹condition› ‹consequence› [else ‹alternative›]
   * ```
   */
  export interface IfStatement {
    /** `statement` */
    alternative?: Child<Kind.Statement>;
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
    /** `statement` */
    consequence: Child<Kind.Statement>;
  }
  /**
   * The input of `b.importDeclaration()`: a `import_declaration`.
   *
   * ```text
   * import [static] (identifier | scoped_identifier) [. asterisk] ;
   * ```
   */
  export interface ImportDeclaration {
    /** The children, in order. Each is one of `asterisk`, `identifier`, `scoped_identifier` */
    children: (Child<"asterisk" | "identifier" | "scoped_identifier"> | Leaf | string)[];
    /** Prints the `static` keyword. */
    static?: boolean;
  }
  /**
   * The input of `b.inferredParameters()`: a `inferred_parameters`.
   *
   * ```text
   * ( identifier [, identifier…] )
   * ```
   */
  export interface InferredParameters {
    /** The children, in order. Each is `identifier` */
    children: (Child<"identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.instanceofExpression()`: a `instanceof_expression`.
   *
   * ```text
   * ‹left› instanceof [final] (‹right› [‹name›] | ‹pattern›)
   * ```
   */
  export interface InstanceofExpression {
    /** `expression` */
    left: Child<Kind.Expression> | Leaf | string;
    /** `identifier` */
    name?: Child<"identifier"> | Leaf | string;
    /** `record_pattern` */
    pattern?: Child<"record_pattern">;
    /** `_type` */
    right?: Child<Kind.Type> | Leaf | string;
    /** Prints the `final` keyword. */
    final?: boolean;
  }
  /**
   * The input of `b.interfaceBody()`: a `interface_body`.
   *
   * ```text
   * { [(constant_declaration | enum_declaration | method_declaration | class_declaration | interface_declaration | record_declaration | annotat…
   * ```
   */
  export interface InterfaceBody {
    /** The children, in order. Each is one of `annotation_type_declaration`, `class_declaration`, `constant_declaration`, `enum_declaration`, `interface_declaration`, `method_declaration`, … */
    children?: Child<
      | "annotation_type_declaration"
      | "class_declaration"
      | "constant_declaration"
      | "enum_declaration"
      | "interface_declaration"
      | "method_declaration"
      | "record_declaration"
    >[];
  }
  /**
   * The input of `b.interfaceDeclaration()`: a `interface_declaration`.
   *
   * ```text
   * [modifiers] interface ‹name› [‹typeParameters›] [extends_interfaces] [‹permits›] ‹body›
   * ```
   */
  export interface InterfaceDeclaration {
    /** `interface_body`. Leave it out for an empty `interface_body`. */
    body?: Child<"interface_body">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `permits` */
    permits?: Child<"permits">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `extends_interfaces`, `modifiers` */
    children?: Child<"extends_interfaces" | "modifiers">[];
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
   * ‹parameters› -> ‹body›
   * ```
   */
  export interface LambdaExpression {
    /** One of `block`, `expression`. Leave it out for an empty `block`. */
    body?: Child<"block" | Kind.Expression> | Leaf | string;
    /** One of `formal_parameters`, `identifier`, `inferred_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters" | "identifier" | "inferred_parameters"> | Leaf | string;
  }
  /**
   * The input of `b.localVariableDeclaration()`: a `local_variable_declaration`.
   *
   * ```text
   * [modifiers] ‹type› ‹declarator› [, ‹declarator›…] ;
   * ```
   */
  export interface LocalVariableDeclaration {
    /** `variable_declarator` */
    declarator: Many<Child<"variable_declarator">>;
    /** `_unannotated_type` */
    type: Child<Kind.UnannotatedType> | Leaf | string;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.markerAnnotation()`: a `marker_annotation`.
   *
   * ```text
   * @ ‹name›
   * ```
   */
  export interface MarkerAnnotation {
    /** One of `identifier`, `scoped_identifier` */
    name: Child<"identifier" | "scoped_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.methodDeclaration()`: a `method_declaration`.
   *
   * ```text
   * [modifiers] [‹typeParameters› [(marker_annotation | annotation)…]] ‹type› ‹name› ‹parameters› [‹dimensions›] [throws] (‹body› | ;)
   * ```
   */
  export interface MethodDeclaration {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** `dimensions` */
    dimensions?: Child<"dimensions">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** `_unannotated_type` */
    type: Child<Kind.UnannotatedType> | Leaf | string;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is one of `annotation`, `marker_annotation`, `modifiers`, `throws` */
    children?: Child<"annotation" | "marker_annotation" | "modifiers" | "throws">[];
  }
  /**
   * The input of `b.methodInvocation()`: a `method_invocation`.
   *
   * ```text
   * (‹name› | ‹object› . [super .] [‹typeArguments›] ‹name›) ‹arguments›
   * ```
   */
  export interface MethodInvocation {
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** One of `primary_expression`, `super` */
    object?: Child<Kind.PrimaryExpression | "super"> | Leaf | string;
    /** `type_arguments`. Leave it out for an empty `type_arguments`. */
    typeArguments?: Child<"type_arguments">;
    /** The children, in order. Each is `super` */
    children?: (Child<"super"> | Leaf | string)[];
  }
  /**
   * The input of `b.methodReference()`: a `method_reference`.
   *
   * ```text
   * (primary_expression | super) :: [type_arguments] (new | identifier)
   * ```
   */
  export interface MethodReference {
    /** The children, in order. Each is one of `_type`, `primary_expression`, `super`, `type_arguments` */
    children?: (
      | Child<Kind.Type | Kind.PrimaryExpression | "super" | "type_arguments">
      | Leaf
      | string
    )[];
    /** Prints the `new` keyword. */
    new?: boolean;
  }
  /**
   * The input of `b.modifiers()`: a `modifiers`.
   *
   * ```text
   * ((marker_annotation | annotation) | public | protected | private | abstract | static | final | strictfp | default | synchronized | native |…
   * ```
   */
  export interface Modifiers {
    /** The children, in order. Each is one of `annotation`, `marker_annotation` */
    children?: Child<"annotation" | "marker_annotation">[];
    /** Prints the `abstract` keyword. */
    abstract?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
    /** Prints the `final` keyword. */
    final?: boolean;
    /** Prints the `native` keyword. */
    native?: boolean;
    /** Prints the `non-sealed` keyword. */
    "non-sealed"?: boolean;
    /** Prints the `private` keyword. */
    private?: boolean;
    /** Prints the `protected` keyword. */
    protected?: boolean;
    /** Prints the `public` keyword. */
    public?: boolean;
    /** Prints the `sealed` keyword. */
    sealed?: boolean;
    /** Prints the `static` keyword. */
    static?: boolean;
    /** Prints the `strictfp` keyword. */
    strictfp?: boolean;
    /** Prints the `synchronized` keyword. */
    synchronized?: boolean;
    /** Prints the `transient` keyword. */
    transient?: boolean;
    /** Prints the `volatile` keyword. */
    volatile?: boolean;
  }
  /**
   * The input of `b.moduleBody()`: a `module_body`.
   *
   * ```text
   * { [module_directive…] }
   * ```
   */
  export interface ModuleBody {
    /** The children, in order. Each is `module_directive` */
    children?: Child<Kind.ModuleDirective>[];
  }
  /**
   * The input of `b.moduleDeclaration()`: a `module_declaration`.
   *
   * ```text
   * [(marker_annotation | annotation)…] [open] module ‹name› ‹body›
   * ```
   */
  export interface ModuleDeclaration {
    /** `module_body`. Leave it out for an empty `module_body`. */
    body?: Child<"module_body">;
    /** One of `identifier`, `scoped_identifier` */
    name: Child<"identifier" | "scoped_identifier"> | Leaf | string;
    /** The children, in order. Each is one of `annotation`, `marker_annotation` */
    children?: Child<"annotation" | "marker_annotation">[];
    /** Prints the `open` keyword. */
    open?: boolean;
  }
  /**
   * The input of `b.objectCreationExpression()`: a `object_creation_expression`.
   *
   * ```text
   * (new ([(marker_annotation | annotation)…] ‹typeArguments› [(marker_annotation | annotation)…] | [(marker_annotation | annotation)…]) ‹type›…
   * ```
   */
  export interface ObjectCreationExpression {
    /** `argument_list`. Leave it out for an empty `argument_list`. */
    arguments?: Child<"argument_list">;
    /** `_simple_type` */
    type: Child<Kind.SimpleType> | Leaf | string;
    /** `type_arguments`. Leave it out for an empty `type_arguments`. */
    typeArguments?: Child<"type_arguments">;
    /** The children, in order. Each is one of `annotation`, `class_body`, `marker_annotation`, `primary_expression` */
    children?: (
      | Child<"annotation" | "class_body" | "marker_annotation" | Kind.PrimaryExpression>
      | Leaf
      | string
    )[];
    /** Prints the `new` keyword. */
    new?: boolean;
  }
  /**
   * The input of `b.opensModuleDirective()`: a `opens_module_directive`.
   *
   * ```text
   * opens ‹package› [to ‹modules› [, ‹modules›…]] ;
   * ```
   */
  export interface OpensModuleDirective {
    /** One of `identifier`, `scoped_identifier` */
    modules?: Many<Child<"identifier" | "scoped_identifier"> | Leaf | string>;
    /** One of `identifier`, `scoped_identifier` */
    package: Child<"identifier" | "scoped_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.packageDeclaration()`: a `package_declaration`.
   *
   * ```text
   * [(marker_annotation | annotation)…] package (identifier | scoped_identifier) ;
   * ```
   */
  export interface PackageDeclaration {
    /** The children, in order. Each is one of `annotation`, `identifier`, `marker_annotation`, `scoped_identifier` */
    children: (
      | Child<"annotation" | "identifier" | "marker_annotation" | "scoped_identifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.parenthesizedExpression()`: a `parenthesized_expression`.
   *
   * ```text
   * ( expression )
   * ```
   */
  export interface ParenthesizedExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.pattern()`: a `pattern`.
   *
   * ```text
   * (type_pattern | record_pattern)
   * ```
   */
  export interface Pattern {
    /** The children, in order. Each is one of `record_pattern`, `type_pattern` */
    children: Child<"record_pattern" | "type_pattern">[];
  }
  /**
   * The input of `b.permits()`: a `permits`.
   *
   * ```text
   * permits type_list
   * ```
   */
  export interface Permits {
    /** The children, in order. Each is `type_list` */
    children: Child<"type_list">[];
  }
  /**
   * The input of `b.program()`: a `program`.
   *
   * ```text
   * [(statement | method_declaration)…]
   * ```
   */
  export interface Program {
    /** The children, in order. Each is one of `method_declaration`, `statement` */
    children?: Child<"method_declaration" | Kind.Statement>[];
  }
  /**
   * The input of `b.providesModuleDirective()`: a `provides_module_directive`.
   *
   * ```text
   * provides ‹provided› with (identifier | scoped_identifier) [, ‹provider›…] ;
   * ```
   */
  export interface ProvidesModuleDirective {
    /** One of `identifier`, `scoped_identifier` */
    provided: Child<"identifier" | "scoped_identifier"> | Leaf | string;
    /** One of `identifier`, `scoped_identifier` */
    provider?: Many<Child<"identifier" | "scoped_identifier"> | Leaf | string>;
    /** The children, in order. Each is one of `identifier`, `scoped_identifier` */
    children: (Child<"identifier" | "scoped_identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.receiverParameter()`: a `receiver_parameter`.
   *
   * ```text
   * [(marker_annotation | annotation)…] [identifier .…] this
   * ```
   */
  export interface ReceiverParameter {
    /** The children, in order. Each is one of `_unannotated_type`, `annotation`, `identifier`, `marker_annotation`, `this` */
    children: (
      | Child<Kind.UnannotatedType | "annotation" | "identifier" | "marker_annotation" | "this">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.recordDeclaration()`: a `record_declaration`.
   *
   * ```text
   * [modifiers] record ‹name› [‹typeParameters›] ‹parameters› [‹interfaces›] ‹body›
   * ```
   */
  export interface RecordDeclaration {
    /** `class_body`. Leave it out for an empty `class_body`. */
    body?: Child<"class_body">;
    /** `super_interfaces` */
    interfaces?: Child<"super_interfaces">;
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** `type_parameters` */
    typeParameters?: Child<"type_parameters">;
    /** The children, in order. Each is `modifiers` */
    children?: Child<"modifiers">[];
  }
  /**
   * The input of `b.recordPattern()`: a `record_pattern`.
   *
   * ```text
   * (identifier | generic_type) record_pattern_body
   * ```
   */
  export interface RecordPattern {
    /** The children, in order. Each is one of `generic_type`, `identifier`, `record_pattern_body` */
    children?: (Child<"generic_type" | "identifier" | "record_pattern_body"> | Leaf | string)[];
  }
  /**
   * The input of `b.recordPatternBody()`: a `record_pattern_body`.
   *
   * ```text
   * ( [(record_pattern_component | record_pattern) [, (record_pattern_component | record_pattern)…]] )
   * ```
   */
  export interface RecordPatternBody {
    /** The children, in order. Each is one of `record_pattern`, `record_pattern_component` */
    children?: Child<"record_pattern" | "record_pattern_component">[];
  }
  /**
   * The input of `b.recordPatternComponent()`: a `record_pattern_component`.
   *
   * ```text
   * (underscore_pattern | identifier)
   * ```
   */
  export interface RecordPatternComponent {
    /** The children, in order. Each is one of `_unannotated_type`, `identifier`, `underscore_pattern` */
    children: (Child<Kind.UnannotatedType | "identifier" | "underscore_pattern"> | Leaf | string)[];
  }
  /**
   * The input of `b.requiresModuleDirective()`: a `requires_module_directive`.
   *
   * ```text
   * requires [‹modifiers›…] ‹module› ;
   * ```
   */
  export interface RequiresModuleDirective {
    /** `requires_modifier` */
    modifiers?: Many<Child<"requires_modifier"> | Leaf | string>;
    /** One of `identifier`, `scoped_identifier` */
    module: Child<"identifier" | "scoped_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.resource()`: a `resource`.
   *
   * ```text
   * ([modifiers] ‹type› ‹name› [‹dimensions›] = ‹value› | identifier | field_access)
   * ```
   */
  export interface Resource {
    /** `dimensions` */
    dimensions?: Child<"dimensions">;
    /** One of `identifier`, `underscore_pattern` */
    name?: Child<"identifier" | "underscore_pattern"> | Leaf | string;
    /** `_unannotated_type` */
    type?: Child<Kind.UnannotatedType> | Leaf | string;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is one of `field_access`, `identifier`, `modifiers` */
    children?: (Child<"field_access" | "identifier" | "modifiers"> | Leaf | string)[];
  }
  /**
   * The input of `b.resourceSpecification()`: a `resource_specification`.
   *
   * ```text
   * ( resource [; resource…] [;] )
   * ```
   */
  export interface ResourceSpecification {
    /** The children, in order. Each is `resource` */
    children: Child<"resource">[];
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
   * The input of `b.scopedIdentifier()`: a `scoped_identifier`.
   *
   * ```text
   * ‹scope› . ‹name›
   * ```
   */
  export interface ScopedIdentifier {
    /** `identifier` */
    name: Child<"identifier"> | Leaf | string;
    /** One of `identifier`, `scoped_identifier` */
    scope: Child<"identifier" | "scoped_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.scopedTypeIdentifier()`: a `scoped_type_identifier`.
   *
   * ```text
   * (type_identifier | scoped_type_identifier | generic_type) . [(marker_annotation | annotation)…] type_identifier
   * ```
   */
  export interface ScopedTypeIdentifier {
    /** The children, in order. Each is one of `annotation`, `generic_type`, `marker_annotation`, `scoped_type_identifier`, `type_identifier` */
    children: (
      | Child<
          | "annotation"
          | "generic_type"
          | "marker_annotation"
          | "scoped_type_identifier"
          | "type_identifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.spreadParameter()`: a `spread_parameter`.
   *
   * ```text
   * [modifiers] ... [(marker_annotation | annotation)…] variable_declarator
   * ```
   */
  export interface SpreadParameter {
    /** The children, in order. Each is one of `_unannotated_type`, `annotation`, `marker_annotation`, `modifiers`, `variable_declarator` */
    children: (
      | Child<
          | Kind.UnannotatedType
          | "annotation"
          | "marker_annotation"
          | "modifiers"
          | "variable_declarator"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.staticInitializer()`: a `static_initializer`.
   *
   * ```text
   * static block
   * ```
   */
  export interface StaticInitializer {
    /** The children, in order. Each is `block` */
    children?: Child<"block">[];
  }
  /**
   * The input of `b.stringInterpolation()`: a `string_interpolation`.
   *
   * ```text
   * \{ expression }
   * ```
   */
  export interface StringInterpolation {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.stringLiteral()`: a `string_literal`.
   *
   * ```text
   * (" [(string_fragment | escape_sequence | string_interpolation)…] " | """ [(multiline_string_fragment | (\ ‹text› | escape_sequence) | strin…
   * ```
   */
  export interface StringLiteral {
    /** The children, in order. Each is one of `escape_sequence`, `multiline_string_fragment`, `string_fragment`, `string_interpolation` */
    children?: (
      | Child<
          | "escape_sequence"
          | "multiline_string_fragment"
          | "string_fragment"
          | "string_interpolation"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.superInterfaces()`: a `super_interfaces`.
   *
   * ```text
   * implements type_list
   * ```
   */
  export interface SuperInterfaces {
    /** The children, in order. Each is `type_list` */
    children: Child<"type_list">[];
  }
  /**
   * The input of `b.superclass()`: a `superclass`.
   *
   * ```text
   * extends
   * ```
   */
  export interface Superclass {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.switchBlock()`: a `switch_block`.
   *
   * ```text
   * { ([switch_block_statement_group…] | [switch_rule…]) }
   * ```
   */
  export interface SwitchBlock {
    /** The children, in order. Each is one of `switch_block_statement_group`, `switch_rule` */
    children?: Child<"switch_block_statement_group" | "switch_rule">[];
  }
  /**
   * The input of `b.switchBlockStatementGroup()`: a `switch_block_statement_group`.
   *
   * ```text
   * switch_label :… [statement…]
   * ```
   */
  export interface SwitchBlockStatementGroup {
    /** The children, in order. Each is one of `statement`, `switch_label` */
    children: Child<Kind.Statement | "switch_label">[];
  }
  /**
   * The input of `b.switchExpression()`: a `switch_expression`.
   *
   * ```text
   * switch ‹condition› ‹body›
   * ```
   */
  export interface SwitchExpression {
    /** `switch_block`. Leave it out for an empty `switch_block`. */
    body?: Child<"switch_block">;
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.switchLabel()`: a `switch_label`.
   *
   * ```text
   * (case (pattern | expression [, expression…]) [guard] | default)
   * ```
   */
  export interface SwitchLabel {
    /** The children, in order. Each is one of `expression`, `guard`, `pattern` */
    children?: (Child<Kind.Expression | "guard" | "pattern"> | Leaf | string)[];
    /** Prints the `case` keyword. */
    case?: boolean;
    /** Prints the `default` keyword. */
    default?: boolean;
  }
  /**
   * The input of `b.switchRule()`: a `switch_rule`.
   *
   * ```text
   * switch_label -> (expression_statement | throw_statement | block)
   * ```
   */
  export interface SwitchRule {
    /** The children, in order. Each is one of `block`, `expression_statement`, `switch_label`, `throw_statement` */
    children?: Child<"block" | "expression_statement" | "switch_label" | "throw_statement">[];
  }
  /**
   * The input of `b.synchronizedStatement()`: a `synchronized_statement`.
   *
   * ```text
   * synchronized parenthesized_expression ‹body›
   * ```
   */
  export interface SynchronizedStatement {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** The children, in order. Each is one of `parenthesized_expression`, `expression` */
    children: (Child<"parenthesized_expression" | Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.templateExpression()`: a `template_expression`.
   *
   * ```text
   * ‹templateProcessor› . ‹templateArgument›
   * ```
   */
  export interface TemplateExpression {
    /** `string_literal` */
    templateArgument: Child<"string_literal">;
    /** `primary_expression` */
    templateProcessor: Child<Kind.PrimaryExpression> | Leaf | string;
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
   * throw expression ;
   * ```
   */
  export interface ThrowStatement {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.throws()`: a `throws`.
   *
   * ```text
   * throws [,…]
   * ```
   */
  export interface Throws {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.tryStatement()`: a `try_statement`.
   *
   * ```text
   * try ‹body› (catch_clause… | [catch_clause…] finally_clause)
   * ```
   */
  export interface TryStatement {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** The children, in order. Each is one of `catch_clause`, `finally_clause` */
    children: Child<"catch_clause" | "finally_clause">[];
  }
  /**
   * The input of `b.tryWithResourcesStatement()`: a `try_with_resources_statement`.
   *
   * ```text
   * try ‹resources› ‹body› [catch_clause…] [finally_clause]
   * ```
   */
  export interface TryWithResourcesStatement {
    /** `block`. Leave it out for an empty `block`. */
    body?: Child<"block">;
    /** `resource_specification` */
    resources: Child<"resource_specification">;
    /** The children, in order. Each is one of `catch_clause`, `finally_clause` */
    children?: Child<"catch_clause" | "finally_clause">[];
  }
  /**
   * The input of `b.typeArguments()`: a `type_arguments`.
   *
   * ```text
   * < [wildcard [, wildcard…]] >
   * ```
   */
  export interface TypeArguments {
    /** The children, in order. Each is one of `_type`, `wildcard` */
    children?: (Child<Kind.Type | "wildcard"> | Leaf | string)[];
  }
  /**
   * The input of `b.typeBound()`: a `type_bound`.
   *
   * ```text
   * extends [&…]
   * ```
   */
  export interface TypeBound {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.typeList()`: a `type_list`.
   *
   * ```text
   * [,…]
   * ```
   */
  export interface TypeList {
    /** The children, in order. Each is `_type` */
    children: (Child<Kind.Type> | Leaf | string)[];
  }
  /**
   * The input of `b.typeParameter()`: a `type_parameter`.
   *
   * ```text
   * [(marker_annotation | annotation)…] type_identifier [type_bound]
   * ```
   */
  export interface TypeParameter {
    /** The children, in order. Each is one of `annotation`, `marker_annotation`, `type_bound`, `type_identifier` */
    children: (
      | Child<"annotation" | "marker_annotation" | "type_bound" | "type_identifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.typeParameters()`: a `type_parameters`.
   *
   * ```text
   * < type_parameter [, type_parameter…] >
   * ```
   */
  export interface TypeParameters {
    /** The children, in order. Each is `type_parameter` */
    children: Child<"type_parameter">[];
  }
  /**
   * The input of `b.typePattern()`: a `type_pattern`.
   *
   * ```text
   * identifier
   * ```
   */
  export interface TypePattern {
    /** The children, in order. Each is one of `_unannotated_type`, `identifier` */
    children: (Child<Kind.UnannotatedType | "identifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.unaryExpression()`: a `unary_expression`.
   *
   * ```text
   * ‹operator› ‹operand›
   * ```
   */
  export interface UnaryExpression {
    /** `expression` */
    operand: Child<Kind.Expression> | Leaf | string;
    /** `!`, `+`, `-`, `~` */
    operator: "!" | "+" | "-" | "~";
  }
  /**
   * The input of `b.updateExpression()`: a `update_expression`.
   *
   * ```text
   * (expression ++ | expression -- | ++ expression | -- expression)
   * ```
   */
  export interface UpdateExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.usesModuleDirective()`: a `uses_module_directive`.
   *
   * ```text
   * uses ‹type› ;
   * ```
   */
  export interface UsesModuleDirective {
    /** One of `identifier`, `scoped_identifier` */
    type: Child<"identifier" | "scoped_identifier"> | Leaf | string;
  }
  /**
   * The input of `b.variableDeclarator()`: a `variable_declarator`.
   *
   * ```text
   * ‹name› [‹dimensions›] [= ‹value›]
   * ```
   */
  export interface VariableDeclarator {
    /** `dimensions` */
    dimensions?: Child<"dimensions">;
    /** One of `identifier`, `underscore_pattern` */
    name: Child<"identifier" | "underscore_pattern"> | Leaf | string;
    /** One of `array_initializer`, `expression`. Leave it out for an empty `array_initializer`. */
    value?: Child<"array_initializer" | Kind.Expression> | Leaf | string;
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
    body: Child<Kind.Statement>;
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.wildcard()`: a `wildcard`.
   *
   * ```text
   * [(marker_annotation | annotation)…] ? [extends | super]
   * ```
   */
  export interface Wildcard {
    /** The children, in order. Each is one of `_type`, `annotation`, `marker_annotation`, `super` */
    children?: (Child<Kind.Type | "annotation" | "marker_annotation" | "super"> | Leaf | string)[];
    /** Prints the `extends` keyword. */
    extends?: boolean;
  }
  /**
   * The input of `b.yieldStatement()`: a `yield_statement`.
   *
   * ```text
   * yield expression ;
   * ```
   */
  export interface YieldStatement {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * Builds a `annotated_type`.
   *
   * ```text
   * (marker_annotation | annotation)…
   * ```
   *
   * Required: `children`.
   */
  annotatedType(
    input:
      | Input.AnnotatedType
      | (Child<Kind.UnannotatedType | "annotation" | "marker_annotation"> | Leaf | string)[],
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
   * Builds a `annotation_argument_list`.
   *
   * ```text
   * ( ((expression | element_value_array_initializer | (marker_annotation | annotation)) | [element_value_pair [, element_value_pair…]]) )
   * ```
   *
   * Optional: `children`.
   */
  annotationArgumentList(
    input?:
      | Input.AnnotationArgumentList
      | (
          | Child<
              | "annotation"
              | "element_value_array_initializer"
              | "element_value_pair"
              | Kind.Expression
              | "marker_annotation"
            >
          | Leaf
          | string
        )[],
  ): Built<"annotation_argument_list">;
  /**
   * Builds a `annotation_type_body`.
   *
   * ```text
   * { [(annotation_type_element_declaration | constant_declaration | class_declaration | interface_declaration | enum_declaration | annotation_…
   * ```
   *
   * Optional: `children`.
   */
  annotationTypeBody(
    input?:
      | Input.AnnotationTypeBody
      | Child<
          | "annotation_type_declaration"
          | "annotation_type_element_declaration"
          | "class_declaration"
          | "constant_declaration"
          | "enum_declaration"
          | "interface_declaration"
        >[],
  ): Built<"annotation_type_body">;
  /**
   * Builds a `annotation_type_declaration`.
   *
   * ```text
   * [modifiers] @interface ‹name› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   */
  annotationTypeDeclaration(
    input: Input.AnnotationTypeDeclaration,
  ): Built<"annotation_type_declaration">;
  /**
   * Builds a `annotation_type_element_declaration`.
   *
   * ```text
   * [modifiers] ‹type› ‹name› ( ) [‹dimensions›] [default ‹value›] ;
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `dimensions`, `value`, `children`.
   */
  annotationTypeElementDeclaration(
    input: Input.AnnotationTypeElementDeclaration,
  ): Built<"annotation_type_element_declaration">;
  /**
   * Builds a `argument_list`.
   *
   * ```text
   * ( [expression [, expression…]] )
   * ```
   *
   * Optional: `children`.
   */
  argumentList(
    input?: Input.ArgumentList | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"argument_list">;
  /**
   * Builds a `array_access`.
   *
   * ```text
   * ‹array› [ ‹index› ]
   * ```
   *
   * Required: `array`, `index`.
   */
  arrayAccess(input: Input.ArrayAccess): Built<"array_access">;
  /**
   * Builds a `array_creation_expression`.
   *
   * ```text
   * new [(marker_annotation | annotation)…] ‹type› (‹dimensions› [‹dimensions›] | ‹dimensions› ‹value›)
   * ```
   *
   * Required: `dimensions`, `type`.
   * Optional: `value`, `children`.
   */
  arrayCreationExpression(input: Input.ArrayCreationExpression): Built<"array_creation_expression">;
  /**
   * Builds a `array_initializer`.
   *
   * ```text
   * { [(expression | array_initializer) [, (expression | array_initializer)…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  arrayInitializer(
    input?:
      | Input.ArrayInitializer
      | (Child<"array_initializer" | Kind.Expression> | Leaf | string)[],
  ): Built<"array_initializer">;
  /**
   * Builds a `array_type`.
   *
   * ```text
   * ‹element› ‹dimensions›
   * ```
   *
   * Required: `dimensions`, `element`.
   */
  arrayType(input: Input.ArrayType): Built<"array_type">;
  /**
   * Builds a `assert_statement`.
   *
   * ```text
   * (assert expression ; | assert expression : expression ;)
   * ```
   *
   * Required: `children`.
   * Keywords: `assert`.
   */
  assertStatement(
    input: Input.AssertStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"assert_statement">;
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
   * A `asterisk`, from its text.
   *
   * ```text
   * *
   * ```
   */
  asterisk(text?: string): Built<"asterisk">;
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
  block(input?: Input.Block | Child<Kind.Statement>[]): Built<"block">;
  /**
   * Builds a `break_statement`.
   *
   * ```text
   * break [identifier] ;
   * ```
   *
   * Optional: `children`.
   */
  breakStatement(
    input?: Input.BreakStatement | (Child<"identifier"> | Leaf | string)[],
  ): Built<"break_statement">;
  /**
   * Builds a `cast_expression`.
   *
   * ```text
   * (( ‹type› ) ‹value› | ( ‹type› [& ‹type›…] ) ‹value›)
   * ```
   *
   * Required: `type`, `value`.
   */
  castExpression(input: Input.CastExpression): Built<"cast_expression">;
  /**
   * Builds a `catch_clause`.
   *
   * ```text
   * catch ( catch_formal_parameter ) ‹body›
   * ```
   *
   * Required: `children`.
   * Optional: `body`.
   */
  catchClause(input: Input.CatchClause | Child<"catch_formal_parameter">[]): Built<"catch_clause">;
  /**
   * Builds a `catch_formal_parameter`.
   *
   * ```text
   * [modifiers] catch_type ‹name› [‹dimensions›]
   * ```
   *
   * Required: `name`, `children`.
   * Optional: `dimensions`.
   */
  catchFormalParameter(input: Input.CatchFormalParameter): Built<"catch_formal_parameter">;
  /**
   * Builds a `catch_type`.
   *
   * ```text
   * [|…]
   * ```
   *
   * Required: `children`.
   */
  catchType(
    input: Input.CatchType | (Child<Kind.UnannotatedType> | Leaf | string)[],
  ): Built<"catch_type">;
  /**
   * Builds a `class_body`.
   *
   * ```text
   * { [(field_declaration | record_declaration | method_declaration | compact_constructor_declaration | class_declaration | interface_declarati…
   * ```
   *
   * Optional: `children`.
   */
  classBody(
    input?:
      | Input.ClassBody
      | Child<
          | "annotation_type_declaration"
          | "block"
          | "class_declaration"
          | "compact_constructor_declaration"
          | "constructor_declaration"
          | "enum_declaration"
          | "field_declaration"
          | "interface_declaration"
          | "method_declaration"
          | "record_declaration"
          | "static_initializer"
        >[],
  ): Built<"class_body">;
  /**
   * Builds a `class_declaration`.
   *
   * ```text
   * [modifiers] class ‹name› [‹typeParameters›] [‹superclass›] [‹interfaces›] [‹permits›] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `interfaces`, `permits`, `superclass`, `typeParameters`, `children`.
   */
  classDeclaration(input: Input.ClassDeclaration): Built<"class_declaration">;
  /**
   * Builds a `class_literal`.
   *
   * ```text
   * . class
   * ```
   *
   * Required: `children`.
   */
  classLiteral(
    input: Input.ClassLiteral | (Child<Kind.UnannotatedType> | Leaf | string)[],
  ): Built<"class_literal">;
  /**
   * Builds a `compact_constructor_declaration`.
   *
   * ```text
   * [modifiers] ‹name› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   */
  compactConstructorDeclaration(
    input: Input.CompactConstructorDeclaration,
  ): Built<"compact_constructor_declaration">;
  /**
   * Builds a `constant_declaration`.
   *
   * ```text
   * [modifiers] ‹type› ‹declarator› [, ‹declarator›…] ;
   * ```
   *
   * Required: `declarator`, `type`.
   * Optional: `children`.
   */
  constantDeclaration(input: Input.ConstantDeclaration): Built<"constant_declaration">;
  /**
   * Builds a `constructor_body`.
   *
   * ```text
   * { [explicit_constructor_invocation] [statement…] }
   * ```
   *
   * Optional: `children`.
   */
  constructorBody(
    input?: Input.ConstructorBody | Child<"explicit_constructor_invocation" | Kind.Statement>[],
  ): Built<"constructor_body">;
  /**
   * Builds a `constructor_declaration`.
   *
   * ```text
   * [modifiers] [‹typeParameters›] ‹name› ‹parameters› [throws] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `parameters`, `typeParameters`, `children`.
   */
  constructorDeclaration(input: Input.ConstructorDeclaration): Built<"constructor_declaration">;
  /**
   * Builds a `continue_statement`.
   *
   * ```text
   * continue [identifier] ;
   * ```
   *
   * Optional: `children`.
   */
  continueStatement(
    input?: Input.ContinueStatement | (Child<"identifier"> | Leaf | string)[],
  ): Built<"continue_statement">;
  /**
   * Builds a `dimensions`.
   *
   * ```text
   * [(marker_annotation | annotation)…] [ ]…
   * ```
   *
   * Optional: `children`.
   */
  dimensions(
    input?: Input.Dimensions | Child<"annotation" | "marker_annotation">[],
  ): Built<"dimensions">;
  /**
   * Builds a `dimensions_expr`.
   *
   * ```text
   * [(marker_annotation | annotation)…] [ expression ]
   * ```
   *
   * Required: `children`.
   */
  dimensionsExpr(
    input:
      | Input.DimensionsExpr
      | (Child<"annotation" | Kind.Expression | "marker_annotation"> | Leaf | string)[],
  ): Built<"dimensions_expr">;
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
   * Builds a `element_value_array_initializer`.
   *
   * ```text
   * { [(expression | element_value_array_initializer | (marker_annotation | annotation)) [, (expression | element_value_array_initializer | (ma…
   * ```
   *
   * Optional: `children`.
   */
  elementValueArrayInitializer(
    input?:
      | Input.ElementValueArrayInitializer
      | (
          | Child<
              | "annotation"
              | "element_value_array_initializer"
              | Kind.Expression
              | "marker_annotation"
            >
          | Leaf
          | string
        )[],
  ): Built<"element_value_array_initializer">;
  /**
   * Builds a `element_value_pair`.
   *
   * ```text
   * ‹key› = ‹value›
   * ```
   *
   * Required: `key`.
   * Optional: `value`.
   */
  elementValuePair(input: Input.ElementValuePair): Built<"element_value_pair">;
  /**
   * Builds a `enhanced_for_statement`.
   *
   * ```text
   * for ( [modifiers] ‹type› ‹name› [‹dimensions›] : ‹value› ) ‹body›
   * ```
   *
   * Required: `body`, `name`, `type`, `value`.
   * Optional: `dimensions`, `children`.
   */
  enhancedForStatement(input: Input.EnhancedForStatement): Built<"enhanced_for_statement">;
  /**
   * Builds a `enum_body`.
   *
   * ```text
   * { [enum_constant [, enum_constant…]] [,] [enum_body_declarations] }
   * ```
   *
   * Optional: `children`.
   */
  enumBody(
    input?: Input.EnumBody | Child<"enum_body_declarations" | "enum_constant">[],
  ): Built<"enum_body">;
  /**
   * Builds a `enum_body_declarations`.
   *
   * ```text
   * ; [(field_declaration | record_declaration | method_declaration | compact_constructor_declaration | class_declaration | interface_declarati…
   * ```
   *
   * Optional: `children`.
   */
  enumBodyDeclarations(
    input?:
      | Input.EnumBodyDeclarations
      | Child<
          | "annotation_type_declaration"
          | "block"
          | "class_declaration"
          | "compact_constructor_declaration"
          | "constructor_declaration"
          | "enum_declaration"
          | "field_declaration"
          | "interface_declaration"
          | "method_declaration"
          | "record_declaration"
          | "static_initializer"
        >[],
  ): Built<"enum_body_declarations">;
  /**
   * Builds a `enum_constant`.
   *
   * ```text
   * [modifiers] ‹name› [‹arguments›] [‹body›]
   * ```
   *
   * Required: `name`.
   * Optional: `arguments`, `body`, `children`.
   */
  enumConstant(input: Input.EnumConstant): Built<"enum_constant">;
  /**
   * Builds a `enum_declaration`.
   *
   * ```text
   * [modifiers] enum ‹name› [‹interfaces›] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `interfaces`, `children`.
   */
  enumDeclaration(input: Input.EnumDeclaration): Built<"enum_declaration">;
  /**
   * Builds a `explicit_constructor_invocation`.
   *
   * ```text
   * ([‹typeArguments›] ‹constructor› | ‹object› . [‹typeArguments›] ‹constructor›) ‹arguments› ;
   * ```
   *
   * Required: `constructor`.
   * Optional: `arguments`, `object`, `typeArguments`.
   */
  explicitConstructorInvocation(
    input: Input.ExplicitConstructorInvocation,
  ): Built<"explicit_constructor_invocation">;
  /**
   * Builds a `exports_module_directive`.
   *
   * ```text
   * exports ‹package› [to ‹modules› [, ‹modules›…]] ;
   * ```
   *
   * Required: `package`.
   * Optional: `modules`.
   */
  exportsModuleDirective(input: Input.ExportsModuleDirective): Built<"exports_module_directive">;
  /**
   * Builds a `expression_statement`.
   *
   * ```text
   * expression ;
   * ```
   *
   * Required: `children`.
   */
  expressionStatement(
    input: Input.ExpressionStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"expression_statement">;
  /**
   * Builds a `extends_interfaces`.
   *
   * ```text
   * extends type_list
   * ```
   *
   * Required: `children`.
   */
  extendsInterfaces(
    input: Input.ExtendsInterfaces | Child<"type_list">[],
  ): Built<"extends_interfaces">;
  /**
   * Builds a `field_access`.
   *
   * ```text
   * ‹object› [. super] . ‹field›
   * ```
   *
   * Required: `field`, `object`.
   * Optional: `children`.
   */
  fieldAccess(input: Input.FieldAccess): Built<"field_access">;
  /**
   * Builds a `field_declaration`.
   *
   * ```text
   * [modifiers] ‹type› ‹declarator› [, ‹declarator›…] ;
   * ```
   *
   * Required: `declarator`, `type`.
   * Optional: `children`.
   */
  fieldDeclaration(input: Input.FieldDeclaration): Built<"field_declaration">;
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
   * A `floating_point_type`, from its text.
   *
   * ```text
   * (float | double)
   * ```
   */
  floatingPointType(text?: string): Built<"floating_point_type">;
  /**
   * Builds a `for_statement`.
   *
   * ```text
   * for ( (‹init› | [‹init› [, ‹init›…]] ;) [‹condition›] ; [‹update› [, ‹update›…]] ) ‹body›
   * ```
   *
   * Required: `body`.
   * Optional: `condition`, `init`, `update`.
   */
  forStatement(input: Input.ForStatement): Built<"for_statement">;
  /**
   * Builds a `formal_parameter`.
   *
   * ```text
   * [modifiers] ‹type› ‹name› [‹dimensions›]
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `dimensions`, `children`.
   */
  formalParameter(input: Input.FormalParameter): Built<"formal_parameter">;
  /**
   * Builds a `formal_parameters`.
   *
   * ```text
   * ( (receiver_parameter | [receiver_parameter ,] [(formal_parameter | spread_parameter) [, (formal_parameter | spread_parameter)…]]) )
   * ```
   *
   * Optional: `children`.
   */
  formalParameters(
    input?:
      | Input.FormalParameters
      | Child<"formal_parameter" | "receiver_parameter" | "spread_parameter">[],
  ): Built<"formal_parameters">;
  /**
   * Builds a `generic_type`.
   *
   * ```text
   * (type_identifier | scoped_type_identifier) type_arguments
   * ```
   *
   * Optional: `children`.
   */
  genericType(
    input?:
      | Input.GenericType
      | (Child<"scoped_type_identifier" | "type_arguments" | "type_identifier"> | Leaf | string)[],
  ): Built<"generic_type">;
  /**
   * Builds a `guard`.
   *
   * ```text
   * when expression
   * ```
   *
   * Required: `children`.
   */
  guard(input: Input.Guard | (Child<Kind.Expression> | Leaf | string)[]): Built<"guard">;
  /**
   * Builds a `if_statement`.
   *
   * ```text
   * if ‹condition› ‹consequence› [else ‹alternative›]
   * ```
   *
   * Required: `condition`, `consequence`.
   * Optional: `alternative`.
   */
  ifStatement(input: Input.IfStatement): Built<"if_statement">;
  /**
   * Builds a `import_declaration`.
   *
   * ```text
   * import [static] (identifier | scoped_identifier) [. asterisk] ;
   * ```
   *
   * Required: `children`.
   * Keywords: `static`.
   */
  importDeclaration(
    input:
      | Input.ImportDeclaration
      | (Child<"asterisk" | "identifier" | "scoped_identifier"> | Leaf | string)[],
  ): Built<"import_declaration">;
  /**
   * Builds a `inferred_parameters`.
   *
   * ```text
   * ( identifier [, identifier…] )
   * ```
   *
   * Required: `children`.
   */
  inferredParameters(
    input: Input.InferredParameters | (Child<"identifier"> | Leaf | string)[],
  ): Built<"inferred_parameters">;
  /**
   * Builds a `instanceof_expression`.
   *
   * ```text
   * ‹left› instanceof [final] (‹right› [‹name›] | ‹pattern›)
   * ```
   *
   * Required: `left`.
   * Optional: `name`, `pattern`, `right`.
   * Keywords: `final`.
   */
  instanceofExpression(input: Input.InstanceofExpression): Built<"instanceof_expression">;
  /**
   * A `integral_type`, from its text.
   *
   * ```text
   * (byte | short | int | long | char)
   * ```
   */
  integralType(text?: string): Built<"integral_type">;
  /**
   * Builds a `interface_body`.
   *
   * ```text
   * { [(constant_declaration | enum_declaration | method_declaration | class_declaration | interface_declaration | record_declaration | annotat…
   * ```
   *
   * Optional: `children`.
   */
  interfaceBody(
    input?:
      | Input.InterfaceBody
      | Child<
          | "annotation_type_declaration"
          | "class_declaration"
          | "constant_declaration"
          | "enum_declaration"
          | "interface_declaration"
          | "method_declaration"
          | "record_declaration"
        >[],
  ): Built<"interface_body">;
  /**
   * Builds a `interface_declaration`.
   *
   * ```text
   * [modifiers] interface ‹name› [‹typeParameters›] [extends_interfaces] [‹permits›] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `permits`, `typeParameters`, `children`.
   */
  interfaceDeclaration(input: Input.InterfaceDeclaration): Built<"interface_declaration">;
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
   * ‹parameters› -> ‹body›
   * ```
   *
   * Optional: `body`, `parameters`.
   */
  lambdaExpression(input?: Input.LambdaExpression): Built<"lambda_expression">;
  /**
   * Builds a `local_variable_declaration`.
   *
   * ```text
   * [modifiers] ‹type› ‹declarator› [, ‹declarator›…] ;
   * ```
   *
   * Required: `declarator`, `type`.
   * Optional: `children`.
   */
  localVariableDeclaration(
    input: Input.LocalVariableDeclaration,
  ): Built<"local_variable_declaration">;
  /**
   * Builds a `marker_annotation`.
   *
   * ```text
   * @ ‹name›
   * ```
   *
   * Required: `name`.
   */
  markerAnnotation(input: Input.MarkerAnnotation): Built<"marker_annotation">;
  /**
   * Builds a `method_declaration`.
   *
   * ```text
   * [modifiers] [‹typeParameters› [(marker_annotation | annotation)…]] ‹type› ‹name› ‹parameters› [‹dimensions›] [throws] (‹body› | ;)
   * ```
   *
   * Required: `name`, `type`.
   * Optional: `body`, `dimensions`, `parameters`, `typeParameters`, `children`.
   */
  methodDeclaration(input: Input.MethodDeclaration): Built<"method_declaration">;
  /**
   * Builds a `method_invocation`.
   *
   * ```text
   * (‹name› | ‹object› . [super .] [‹typeArguments›] ‹name›) ‹arguments›
   * ```
   *
   * Required: `name`.
   * Optional: `arguments`, `object`, `typeArguments`, `children`.
   */
  methodInvocation(input: Input.MethodInvocation): Built<"method_invocation">;
  /**
   * Builds a `method_reference`.
   *
   * ```text
   * (primary_expression | super) :: [type_arguments] (new | identifier)
   * ```
   *
   * Optional: `children`.
   * Keywords: `new`.
   */
  methodReference(
    input?:
      | Input.MethodReference
      | (Child<Kind.Type | Kind.PrimaryExpression | "super" | "type_arguments"> | Leaf | string)[],
  ): Built<"method_reference">;
  /**
   * Builds a `modifiers`.
   *
   * ```text
   * ((marker_annotation | annotation) | public | protected | private | abstract | static | final | strictfp | default | synchronized | native |…
   * ```
   *
   * Optional: `children`.
   * Keywords: `abstract`, `default`, `final`, `native`, `non-sealed`, `private`, `protected`, `public`, `sealed`, `static`, `strictfp`, `synchronized`, `transient`, `volatile`.
   */
  modifiers(
    input?: Input.Modifiers | Child<"annotation" | "marker_annotation">[],
  ): Built<"modifiers">;
  /**
   * Builds a `module_body`.
   *
   * ```text
   * { [module_directive…] }
   * ```
   *
   * Optional: `children`.
   */
  moduleBody(input?: Input.ModuleBody | Child<Kind.ModuleDirective>[]): Built<"module_body">;
  /**
   * Builds a `module_declaration`.
   *
   * ```text
   * [(marker_annotation | annotation)…] [open] module ‹name› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `children`.
   * Keywords: `open`.
   */
  moduleDeclaration(input: Input.ModuleDeclaration): Built<"module_declaration">;
  /**
   * A `multiline_string_fragment`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  multilineStringFragment(text?: string): Built<"multiline_string_fragment">;
  /**
   * Builds a `object_creation_expression`.
   *
   * ```text
   * (new ([(marker_annotation | annotation)…] ‹typeArguments› [(marker_annotation | annotation)…] | [(marker_annotation | annotation)…]) ‹type›…
   * ```
   *
   * Required: `type`.
   * Optional: `arguments`, `typeArguments`, `children`.
   * Keywords: `new`.
   */
  objectCreationExpression(
    input: Input.ObjectCreationExpression,
  ): Built<"object_creation_expression">;
  /**
   * Builds a `opens_module_directive`.
   *
   * ```text
   * opens ‹package› [to ‹modules› [, ‹modules›…]] ;
   * ```
   *
   * Required: `package`.
   * Optional: `modules`.
   */
  opensModuleDirective(input: Input.OpensModuleDirective): Built<"opens_module_directive">;
  /**
   * Builds a `package_declaration`.
   *
   * ```text
   * [(marker_annotation | annotation)…] package (identifier | scoped_identifier) ;
   * ```
   *
   * Required: `children`.
   */
  packageDeclaration(
    input:
      | Input.PackageDeclaration
      | (
          | Child<"annotation" | "identifier" | "marker_annotation" | "scoped_identifier">
          | Leaf
          | string
        )[],
  ): Built<"package_declaration">;
  /**
   * Builds a `parenthesized_expression`.
   *
   * ```text
   * ( expression )
   * ```
   *
   * Required: `children`.
   */
  parenthesizedExpression(
    input: Input.ParenthesizedExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"parenthesized_expression">;
  /**
   * Builds a `pattern`.
   *
   * ```text
   * (type_pattern | record_pattern)
   * ```
   *
   * Required: `children`.
   */
  pattern(input: Input.Pattern | Child<"record_pattern" | "type_pattern">[]): Built<"pattern">;
  /**
   * Builds a `permits`.
   *
   * ```text
   * permits type_list
   * ```
   *
   * Required: `children`.
   */
  permits(input: Input.Permits | Child<"type_list">[]): Built<"permits">;
  /**
   * Builds a `program`.
   *
   * ```text
   * [(statement | method_declaration)…]
   * ```
   *
   * Optional: `children`.
   */
  program(input?: Input.Program | Child<"method_declaration" | Kind.Statement>[]): Built<"program">;
  /**
   * Builds a `provides_module_directive`.
   *
   * ```text
   * provides ‹provided› with (identifier | scoped_identifier) [, ‹provider›…] ;
   * ```
   *
   * Required: `provided`, `children`.
   * Optional: `provider`.
   */
  providesModuleDirective(input: Input.ProvidesModuleDirective): Built<"provides_module_directive">;
  /**
   * Builds a `receiver_parameter`.
   *
   * ```text
   * [(marker_annotation | annotation)…] [identifier .…] this
   * ```
   *
   * Required: `children`.
   */
  receiverParameter(
    input:
      | Input.ReceiverParameter
      | (
          | Child<Kind.UnannotatedType | "annotation" | "identifier" | "marker_annotation" | "this">
          | Leaf
          | string
        )[],
  ): Built<"receiver_parameter">;
  /**
   * Builds a `record_declaration`.
   *
   * ```text
   * [modifiers] record ‹name› [‹typeParameters›] ‹parameters› [‹interfaces›] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `body`, `interfaces`, `parameters`, `typeParameters`, `children`.
   */
  recordDeclaration(input: Input.RecordDeclaration): Built<"record_declaration">;
  /**
   * Builds a `record_pattern`.
   *
   * ```text
   * (identifier | generic_type) record_pattern_body
   * ```
   *
   * Optional: `children`.
   */
  recordPattern(
    input?:
      | Input.RecordPattern
      | (Child<"generic_type" | "identifier" | "record_pattern_body"> | Leaf | string)[],
  ): Built<"record_pattern">;
  /**
   * Builds a `record_pattern_body`.
   *
   * ```text
   * ( [(record_pattern_component | record_pattern) [, (record_pattern_component | record_pattern)…]] )
   * ```
   *
   * Optional: `children`.
   */
  recordPatternBody(
    input?: Input.RecordPatternBody | Child<"record_pattern" | "record_pattern_component">[],
  ): Built<"record_pattern_body">;
  /**
   * Builds a `record_pattern_component`.
   *
   * ```text
   * (underscore_pattern | identifier)
   * ```
   *
   * Required: `children`.
   */
  recordPatternComponent(
    input:
      | Input.RecordPatternComponent
      | (Child<Kind.UnannotatedType | "identifier" | "underscore_pattern"> | Leaf | string)[],
  ): Built<"record_pattern_component">;
  /**
   * A `requires_modifier`, from its text.
   *
   * ```text
   * (transitive | static)
   * ```
   */
  requiresModifier(text?: string): Built<"requires_modifier">;
  /**
   * Builds a `requires_module_directive`.
   *
   * ```text
   * requires [‹modifiers›…] ‹module› ;
   * ```
   *
   * Required: `module`.
   * Optional: `modifiers`.
   */
  requiresModuleDirective(input: Input.RequiresModuleDirective): Built<"requires_module_directive">;
  /**
   * Builds a `resource`.
   *
   * ```text
   * ([modifiers] ‹type› ‹name› [‹dimensions›] = ‹value› | identifier | field_access)
   * ```
   *
   * Optional: `dimensions`, `name`, `type`, `value`, `children`.
   */
  resource(
    input?: Input.Resource | (Child<"field_access" | "identifier" | "modifiers"> | Leaf | string)[],
  ): Built<"resource">;
  /**
   * Builds a `resource_specification`.
   *
   * ```text
   * ( resource [; resource…] [;] )
   * ```
   *
   * Required: `children`.
   */
  resourceSpecification(
    input: Input.ResourceSpecification | Child<"resource">[],
  ): Built<"resource_specification">;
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
   * Builds a `scoped_identifier`.
   *
   * ```text
   * ‹scope› . ‹name›
   * ```
   *
   * Required: `name`, `scope`.
   */
  scopedIdentifier(input: Input.ScopedIdentifier): Built<"scoped_identifier">;
  /**
   * Builds a `scoped_type_identifier`.
   *
   * ```text
   * (type_identifier | scoped_type_identifier | generic_type) . [(marker_annotation | annotation)…] type_identifier
   * ```
   *
   * Required: `children`.
   */
  scopedTypeIdentifier(
    input:
      | Input.ScopedTypeIdentifier
      | (
          | Child<
              | "annotation"
              | "generic_type"
              | "marker_annotation"
              | "scoped_type_identifier"
              | "type_identifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"scoped_type_identifier">;
  /**
   * Builds a `spread_parameter`.
   *
   * ```text
   * [modifiers] ... [(marker_annotation | annotation)…] variable_declarator
   * ```
   *
   * Required: `children`.
   */
  spreadParameter(
    input:
      | Input.SpreadParameter
      | (
          | Child<
              | Kind.UnannotatedType
              | "annotation"
              | "marker_annotation"
              | "modifiers"
              | "variable_declarator"
            >
          | Leaf
          | string
        )[],
  ): Built<"spread_parameter">;
  /**
   * Builds a `static_initializer`.
   *
   * ```text
   * static block
   * ```
   *
   * Optional: `children`.
   */
  staticInitializer(
    input?: Input.StaticInitializer | Child<"block">[],
  ): Built<"static_initializer">;
  /**
   * Builds a `string_interpolation`.
   *
   * ```text
   * \{ expression }
   * ```
   *
   * Required: `children`.
   */
  stringInterpolation(
    input: Input.StringInterpolation | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"string_interpolation">;
  /**
   * Builds a `string_literal`.
   *
   * ```text
   * (" [(string_fragment | escape_sequence | string_interpolation)…] " | """ [(multiline_string_fragment | (\ ‹text› | escape_sequence) | strin…
   * ```
   *
   * Optional: `children`.
   */
  stringLiteral(
    input?:
      | Input.StringLiteral
      | (
          | Child<
              | "escape_sequence"
              | "multiline_string_fragment"
              | "string_fragment"
              | "string_interpolation"
            >
          | Leaf
          | string
        )[],
  ): Built<"string_literal">;
  /**
   * Builds a `super_interfaces`.
   *
   * ```text
   * implements type_list
   * ```
   *
   * Required: `children`.
   */
  superInterfaces(input: Input.SuperInterfaces | Child<"type_list">[]): Built<"super_interfaces">;
  /**
   * Builds a `superclass`.
   *
   * ```text
   * extends
   * ```
   *
   * Required: `children`.
   */
  superclass(input: Input.Superclass | (Child<Kind.Type> | Leaf | string)[]): Built<"superclass">;
  /**
   * Builds a `switch_block`.
   *
   * ```text
   * { ([switch_block_statement_group…] | [switch_rule…]) }
   * ```
   *
   * Optional: `children`.
   */
  switchBlock(
    input?: Input.SwitchBlock | Child<"switch_block_statement_group" | "switch_rule">[],
  ): Built<"switch_block">;
  /**
   * Builds a `switch_block_statement_group`.
   *
   * ```text
   * switch_label :… [statement…]
   * ```
   *
   * Required: `children`.
   */
  switchBlockStatementGroup(
    input: Input.SwitchBlockStatementGroup | Child<Kind.Statement | "switch_label">[],
  ): Built<"switch_block_statement_group">;
  /**
   * Builds a `switch_expression`.
   *
   * ```text
   * switch ‹condition› ‹body›
   * ```
   *
   * Required: `condition`.
   * Optional: `body`.
   */
  switchExpression(input: Input.SwitchExpression): Built<"switch_expression">;
  /**
   * Builds a `switch_label`.
   *
   * ```text
   * (case (pattern | expression [, expression…]) [guard] | default)
   * ```
   *
   * Optional: `children`.
   * Keywords: `case`, `default`.
   */
  switchLabel(
    input?: Input.SwitchLabel | (Child<Kind.Expression | "guard" | "pattern"> | Leaf | string)[],
  ): Built<"switch_label">;
  /**
   * Builds a `switch_rule`.
   *
   * ```text
   * switch_label -> (expression_statement | throw_statement | block)
   * ```
   *
   * Optional: `children`.
   */
  switchRule(
    input?:
      | Input.SwitchRule
      | Child<"block" | "expression_statement" | "switch_label" | "throw_statement">[],
  ): Built<"switch_rule">;
  /**
   * Builds a `synchronized_statement`.
   *
   * ```text
   * synchronized parenthesized_expression ‹body›
   * ```
   *
   * Required: `children`.
   * Optional: `body`.
   */
  synchronizedStatement(
    input:
      | Input.SynchronizedStatement
      | (Child<"parenthesized_expression" | Kind.Expression> | Leaf | string)[],
  ): Built<"synchronized_statement">;
  /**
   * Builds a `template_expression`.
   *
   * ```text
   * ‹templateProcessor› . ‹templateArgument›
   * ```
   *
   * Required: `templateArgument`, `templateProcessor`.
   */
  templateExpression(input: Input.TemplateExpression): Built<"template_expression">;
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
   * throw expression ;
   * ```
   *
   * Required: `children`.
   */
  throwStatement(
    input: Input.ThrowStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"throw_statement">;
  /**
   * Builds a `throws`.
   *
   * ```text
   * throws [,…]
   * ```
   *
   * Required: `children`.
   */
  throws(input: Input.Throws | (Child<Kind.Type> | Leaf | string)[]): Built<"throws">;
  /**
   * Builds a `try_statement`.
   *
   * ```text
   * try ‹body› (catch_clause… | [catch_clause…] finally_clause)
   * ```
   *
   * Required: `children`.
   * Optional: `body`.
   */
  tryStatement(
    input: Input.TryStatement | Child<"catch_clause" | "finally_clause">[],
  ): Built<"try_statement">;
  /**
   * Builds a `try_with_resources_statement`.
   *
   * ```text
   * try ‹resources› ‹body› [catch_clause…] [finally_clause]
   * ```
   *
   * Required: `resources`.
   * Optional: `body`, `children`.
   */
  tryWithResourcesStatement(
    input: Input.TryWithResourcesStatement,
  ): Built<"try_with_resources_statement">;
  /**
   * Builds a `type_arguments`.
   *
   * ```text
   * < [wildcard [, wildcard…]] >
   * ```
   *
   * Optional: `children`.
   */
  typeArguments(
    input?: Input.TypeArguments | (Child<Kind.Type | "wildcard"> | Leaf | string)[],
  ): Built<"type_arguments">;
  /**
   * Builds a `type_bound`.
   *
   * ```text
   * extends [&…]
   * ```
   *
   * Required: `children`.
   */
  typeBound(input: Input.TypeBound | (Child<Kind.Type> | Leaf | string)[]): Built<"type_bound">;
  /**
   * Builds a `type_list`.
   *
   * ```text
   * [,…]
   * ```
   *
   * Required: `children`.
   */
  typeList(input: Input.TypeList | (Child<Kind.Type> | Leaf | string)[]): Built<"type_list">;
  /**
   * Builds a `type_parameter`.
   *
   * ```text
   * [(marker_annotation | annotation)…] type_identifier [type_bound]
   * ```
   *
   * Required: `children`.
   */
  typeParameter(
    input:
      | Input.TypeParameter
      | (
          | Child<"annotation" | "marker_annotation" | "type_bound" | "type_identifier">
          | Leaf
          | string
        )[],
  ): Built<"type_parameter">;
  /**
   * Builds a `type_parameters`.
   *
   * ```text
   * < type_parameter [, type_parameter…] >
   * ```
   *
   * Required: `children`.
   */
  typeParameters(input: Input.TypeParameters | Child<"type_parameter">[]): Built<"type_parameters">;
  /**
   * Builds a `type_pattern`.
   *
   * ```text
   * identifier
   * ```
   *
   * Required: `children`.
   */
  typePattern(
    input: Input.TypePattern | (Child<Kind.UnannotatedType | "identifier"> | Leaf | string)[],
  ): Built<"type_pattern">;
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
   * Builds a `update_expression`.
   *
   * ```text
   * (expression ++ | expression -- | ++ expression | -- expression)
   * ```
   *
   * Required: `children`.
   */
  updateExpression(
    input: Input.UpdateExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"update_expression">;
  /**
   * Builds a `uses_module_directive`.
   *
   * ```text
   * uses ‹type› ;
   * ```
   *
   * Required: `type`.
   */
  usesModuleDirective(input: Input.UsesModuleDirective): Built<"uses_module_directive">;
  /**
   * Builds a `variable_declarator`.
   *
   * ```text
   * ‹name› [‹dimensions›] [= ‹value›]
   * ```
   *
   * Required: `name`.
   * Optional: `dimensions`, `value`.
   */
  variableDeclarator(input: Input.VariableDeclarator): Built<"variable_declarator">;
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
   * Builds a `wildcard`.
   *
   * ```text
   * [(marker_annotation | annotation)…] ? [extends | super]
   * ```
   *
   * Optional: `children`.
   * Keywords: `extends`.
   */
  wildcard(
    input?:
      | Input.Wildcard
      | (Child<Kind.Type | "annotation" | "marker_annotation" | "super"> | Leaf | string)[],
  ): Built<"wildcard">;
  /**
   * Builds a `yield_statement`.
   *
   * ```text
   * yield expression ;
   * ```
   *
   * Required: `children`.
   */
  yieldStatement(
    input: Input.YieldStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"yield_statement">;
  /**
   * A `binary_integer_literal`, from its text.
   *
   * ```text
   * (0b | 0B) ‹text› [_ ‹text›…] [l | L]
   * ```
   */
  binaryIntegerLiteral(text?: string): Built<"binary_integer_literal">;
  /**
   * A `block_comment`, from its text.
   *
   * ```text
   * /* ‹text› /
   * ```
   */
  blockComment(text?: string): Built<"block_comment">;
  /**
   * A `boolean_type`, from its text.
   *
   * ```text
   * boolean
   * ```
   */
  booleanType(text?: string): Built<"boolean_type">;
  /**
   * A `character_literal`, from its text.
   *
   * ```text
   * ' ‹text›… '
   * ```
   */
  characterLiteral(text?: string): Built<"character_literal">;
  /**
   * A `decimal_floating_point_literal`, from its text.
   *
   * ```text
   * (‹text› [_ ‹text›…] . [‹text› [_ ‹text›…]] [‹text› [- | +] ‹text› [_ ‹text›…]] [‹text›] | . ‹text› [_ ‹text›…] [‹text› [- | +] ‹text› [_ ‹t…
   * ```
   */
  decimalFloatingPointLiteral(text?: string): Built<"decimal_floating_point_literal">;
  /**
   * A `decimal_integer_literal`, from its text.
   *
   * ```text
   * (0 | ‹text› [[_] ‹text› [‹text› ‹text›…]]) [l | L]
   * ```
   */
  decimalIntegerLiteral(text?: string): Built<"decimal_integer_literal">;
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
   * A `hex_floating_point_literal`, from its text.
   *
   * ```text
   * (0x | 0X) (‹text› [_ ‹text›…] [.] | [‹text› [_ ‹text›…]] . ‹text› [_ ‹text›…]) [‹text› [- | +] (0 | ‹text› [[_] ‹text› [‹text› ‹text›…]]) […
   * ```
   */
  hexFloatingPointLiteral(text?: string): Built<"hex_floating_point_literal">;
  /**
   * A `hex_integer_literal`, from its text.
   *
   * ```text
   * (0x | 0X) ‹text› [_ ‹text›…] [l | L]
   * ```
   */
  hexIntegerLiteral(text?: string): Built<"hex_integer_literal">;
  /**
   * A `identifier`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  identifier(text?: string): Built<"identifier">;
  /**
   * A `line_comment`, from its text.
   *
   * ```text
   * // ‹text›
   * ```
   */
  lineComment(text?: string): Built<"line_comment">;
  /**
   * A `null_literal`, from its text.
   *
   * ```text
   * null
   * ```
   */
  nullLiteral(text?: string): Built<"null_literal">;
  /**
   * A `octal_integer_literal`, from its text.
   *
   * ```text
   * (0o | 0O | 0) ‹text› [_ ‹text›…] [l | L]
   * ```
   */
  octalIntegerLiteral(text?: string): Built<"octal_integer_literal">;
  /**
   * A `string_fragment`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  stringFragment(text?: string): Built<"string_fragment">;
  /** A `super`, from its text. */
  super(text?: string): Built<"super">;
  /** A `this`, from its text. */
  this(text?: string): Built<"this">;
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
  /**
   * A `underscore_pattern`, from its text.
   *
   * ```text
   * _
   * ```
   */
  underscorePattern(text?: string): Built<"underscore_pattern">;
  /**
   * A `void_type`, from its text.
   *
   * ```text
   * void
   * ```
   */
  voidType(text?: string): Built<"void_type">;
}
