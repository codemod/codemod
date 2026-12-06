// Auto-generated from tree-sitter-php
/* eslint-disable */
/* prettier-ignore */
type phpTypes = {"expression":{"type":"expression","named":true,"subtypes":[{"type":"assignment_expression","named":true},{"type":"augmented_assignment_expression","named":true},{"type":"binary_expression","named":true},{"type":"cast_expression","named":true},{"type":"clone_expression","named":true},{"type":"conditional_expression","named":true},{"type":"error_suppression_expression","named":true},{"type":"include_expression","named":true},{"type":"include_once_expression","named":true},{"type":"match_expression","named":true},{"type":"primary_expression","named":true},{"type":"reference_assignment_expression","named":true},{"type":"require_expression","named":true},{"type":"require_once_expression","named":true},{"type":"unary_op_expression","named":true},{"type":"yield_expression","named":true}]},"literal":{"type":"literal","named":true,"subtypes":[{"type":"boolean","named":true},{"type":"encapsed_string","named":true},{"type":"float","named":true},{"type":"heredoc","named":true},{"type":"integer","named":true},{"type":"nowdoc","named":true},{"type":"null","named":true},{"type":"string","named":true}]},"primary_expression":{"type":"primary_expression","named":true,"subtypes":[{"type":"anonymous_function","named":true},{"type":"array_creation_expression","named":true},{"type":"arrow_function","named":true},{"type":"cast_expression","named":true},{"type":"class_constant_access_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"function_call_expression","named":true},{"type":"literal","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"print_intrinsic","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"shell_command_expression","named":true},{"type":"subscript_expression","named":true},{"type":"throw_expression","named":true},{"type":"update_expression","named":true},{"type":"variable_name","named":true}]},"statement":{"type":"statement","named":true,"subtypes":[{"type":"break_statement","named":true},{"type":"class_declaration","named":true},{"type":"compound_statement","named":true},{"type":"const_declaration","named":true},{"type":"continue_statement","named":true},{"type":"declare_statement","named":true},{"type":"do_statement","named":true},{"type":"echo_statement","named":true},{"type":"empty_statement","named":true},{"type":"enum_declaration","named":true},{"type":"exit_statement","named":true},{"type":"expression_statement","named":true},{"type":"for_statement","named":true},{"type":"foreach_statement","named":true},{"type":"function_definition","named":true},{"type":"function_static_declaration","named":true},{"type":"global_declaration","named":true},{"type":"goto_statement","named":true},{"type":"if_statement","named":true},{"type":"interface_declaration","named":true},{"type":"named_label_statement","named":true},{"type":"namespace_definition","named":true},{"type":"namespace_use_declaration","named":true},{"type":"return_statement","named":true},{"type":"switch_statement","named":true},{"type":"trait_declaration","named":true},{"type":"try_statement","named":true},{"type":"unset_statement","named":true},{"type":"while_statement","named":true}]},"type":{"type":"type","named":true,"subtypes":[{"type":"disjunctive_normal_form_type","named":true},{"type":"intersection_type","named":true},{"type":"named_type","named":true},{"type":"optional_type","named":true},{"type":"primitive_type","named":true},{"type":"union_type","named":true}]},"abstract_modifier":{"type":"abstract_modifier","named":true,"fields":{}},"anonymous_class":{"type":"anonymous_class","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"abstract_modifier","named":true},{"type":"arguments","named":true},{"type":"base_clause","named":true},{"type":"class_interface_clause","named":true},{"type":"final_modifier","named":true},{"type":"readonly_modifier","named":true},{"type":"static_modifier","named":true},{"type":"var_modifier","named":true},{"type":"visibility_modifier","named":true}]}},"anonymous_function":{"type":"anonymous_function","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"reference_modifier":{"multiple":false,"required":false,"types":[{"type":"reference_modifier","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"bottom_type","named":true},{"type":"type","named":true}]},"static_modifier":{"multiple":false,"required":false,"types":[{"type":"static_modifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"anonymous_function_use_clause","named":true}]}},"anonymous_function_use_clause":{"type":"anonymous_function_use_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"by_ref","named":true},{"type":"variable_name","named":true}]}},"argument":{"type":"argument","named":true,"fields":{"name":{"multiple":false,"required":false,"types":[{"type":"name","named":true}]},"reference_modifier":{"multiple":false,"required":false,"types":[{"type":"reference_modifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"name","named":true},{"type":"variadic_unpacking","named":true}]}},"arguments":{"type":"arguments","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"argument","named":true},{"type":"variadic_placeholder","named":true}]}},"array_creation_expression":{"type":"array_creation_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"array_element_initializer","named":true}]}},"array_element_initializer":{"type":"array_element_initializer","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"by_ref","named":true},{"type":"expression","named":true},{"type":"variadic_unpacking","named":true}]}},"arrow_function":{"type":"arrow_function","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"reference_modifier":{"multiple":false,"required":false,"types":[{"type":"reference_modifier","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"bottom_type","named":true},{"type":"type","named":true}]},"static_modifier":{"multiple":false,"required":false,"types":[{"type":"static_modifier","named":true}]}}},"assignment_expression":{"type":"assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"cast_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"function_call_expression","named":true},{"type":"list_literal","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"attribute":{"type":"attribute","named":true,"fields":{"parameters":{"multiple":false,"required":false,"types":[{"type":"arguments","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"name","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true}]}},"attribute_group":{"type":"attribute_group","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute","named":true}]}},"attribute_list":{"type":"attribute_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"attribute_group","named":true}]}},"augmented_assignment_expression":{"type":"augmented_assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"cast_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"function_call_expression","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"base_clause":{"type":"base_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"name","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true}]}},"binary_expression":{"type":"binary_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":true,"types":[]},"right":{"multiple":false,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"expression","named":true},{"type":"member_access_expression","named":true},{"type":"name","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}}},"boolean":{"type":"boolean","named":true,"fields":{}},"break_statement":{"type":"break_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"by_ref":{"type":"by_ref","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"cast_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"function_call_expression","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}},"case_statement":{"type":"case_statement","named":true,"fields":{"value":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}},"cast_expression":{"type":"cast_expression","named":true,"fields":{"type":{"multiple":false,"required":true,"types":[{"type":"cast_type","named":true}]},"value":{"multiple":false,"required":true,"types":[{"type":"clone_expression","named":true},{"type":"error_suppression_expression","named":true},{"type":"include_expression","named":true},{"type":"include_once_expression","named":true},{"type":"primary_expression","named":true},{"type":"unary_op_expression","named":true}]}}},"cast_type":{"type":"cast_type","named":true,"fields":{}},"catch_clause":{"type":"catch_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"variable_name","named":true}]},"type":{"multiple":false,"required":true,"types":[{"type":"type_list","named":true}]}}},"class_constant_access_expression":{"type":"class_constant_access_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"array_creation_expression","named":true},{"type":"cast_expression","named":true},{"type":"class_constant_access_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"encapsed_string","named":true},{"type":"function_call_expression","named":true},{"type":"heredoc","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nowdoc","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"relative_scope","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}},"class_declaration":{"type":"class_declaration","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"abstract_modifier","named":true},{"type":"base_clause","named":true},{"type":"class_interface_clause","named":true},{"type":"final_modifier","named":true},{"type":"readonly_modifier","named":true},{"type":"static_modifier","named":true},{"type":"var_modifier","named":true},{"type":"visibility_modifier","named":true}]}},"class_interface_clause":{"type":"class_interface_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"name","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true}]}},"clone_expression":{"type":"clone_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"primary_expression","named":true}]}},"colon_block":{"type":"colon_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}},"compound_statement":{"type":"compound_statement","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}},"conditional_expression":{"type":"conditional_expression","named":true,"fields":{"alternative":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]},"body":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"const_declaration":{"type":"const_declaration","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"abstract_modifier","named":true},{"type":"const_element","named":true},{"type":"final_modifier","named":true},{"type":"readonly_modifier","named":true},{"type":"static_modifier","named":true},{"type":"var_modifier","named":true},{"type":"visibility_modifier","named":true}]}},"const_element":{"type":"const_element","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"name","named":true}]}},"continue_statement":{"type":"continue_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"declaration_list":{"type":"declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"const_declaration","named":true},{"type":"method_declaration","named":true},{"type":"property_declaration","named":true},{"type":"use_declaration","named":true}]}},"declare_directive":{"type":"declare_directive","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"literal","named":true}]}},"declare_statement":{"type":"declare_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"declare_directive","named":true},{"type":"statement","named":true}]}},"default_statement":{"type":"default_statement","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]}},"disjunctive_normal_form_type":{"type":"disjunctive_normal_form_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"intersection_type","named":true},{"type":"named_type","named":true},{"type":"optional_type","named":true},{"type":"primitive_type","named":true}]}},"do_statement":{"type":"do_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"dynamic_variable_name":{"type":"dynamic_variable_name","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"expression","named":true},{"type":"variable_name","named":true}]}},"echo_statement":{"type":"echo_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"else_clause":{"type":"else_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"colon_block","named":true},{"type":"statement","named":true}]}}},"else_if_clause":{"type":"else_if_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"colon_block","named":true},{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"empty_statement":{"type":"empty_statement","named":true,"fields":{}},"encapsed_string":{"type":"encapsed_string","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"dynamic_variable_name","named":true},{"type":"escape_sequence","named":true},{"type":"expression","named":true},{"type":"member_access_expression","named":true},{"type":"string_content","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}},"enum_case":{"type":"enum_case","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"enum_declaration":{"type":"enum_declaration","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"enum_declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"class_interface_clause","named":true},{"type":"primitive_type","named":true}]}},"enum_declaration_list":{"type":"enum_declaration_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"enum_case","named":true},{"type":"method_declaration","named":true},{"type":"use_declaration","named":true}]}},"error_suppression_expression":{"type":"error_suppression_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"exit_statement":{"type":"exit_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"expression_statement":{"type":"expression_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"final_modifier":{"type":"final_modifier","named":true,"fields":{}},"finally_clause":{"type":"finally_clause","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]}}},"for_statement":{"type":"for_statement","named":true,"fields":{"body":{"multiple":true,"required":false,"types":[{"type":"statement","named":true}]},"condition":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]},"initialize":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]},"update":{"multiple":false,"required":false,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}}},"foreach_statement":{"type":"foreach_statement","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"colon_block","named":true},{"type":"statement","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"by_ref","named":true},{"type":"expression","named":true},{"type":"list_literal","named":true},{"type":"pair","named":true}]}},"formal_parameters":{"type":"formal_parameters","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"property_promotion_parameter","named":true},{"type":"simple_parameter","named":true},{"type":"variadic_parameter","named":true}]}},"function_call_expression":{"type":"function_call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"arguments","named":true}]},"function":{"multiple":false,"required":true,"types":[{"type":"array_creation_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"encapsed_string","named":true},{"type":"function_call_expression","named":true},{"type":"heredoc","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nowdoc","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"scoped_call_expression","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}}},"function_definition":{"type":"function_definition","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"bottom_type","named":true},{"type":"type","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"reference_modifier","named":true}]}},"function_static_declaration":{"type":"function_static_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"static_variable_declaration","named":true}]}},"global_declaration":{"type":"global_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"variable_name","named":true}]}},"goto_statement":{"type":"goto_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}},"heredoc":{"type":"heredoc","named":true,"fields":{"end_tag":{"multiple":false,"required":true,"types":[{"type":"heredoc_end","named":true}]},"identifier":{"multiple":false,"required":true,"types":[{"type":"heredoc_start","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"heredoc_body","named":true}]}}},"heredoc_body":{"type":"heredoc_body","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"escape_sequence","named":true},{"type":"expression","named":true},{"type":"member_access_expression","named":true},{"type":"string_content","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}},"if_statement":{"type":"if_statement","named":true,"fields":{"alternative":{"multiple":true,"required":false,"types":[{"type":"else_clause","named":true},{"type":"else_if_clause","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"colon_block","named":true},{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"include_expression":{"type":"include_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"include_once_expression":{"type":"include_once_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"interface_declaration":{"type":"interface_declaration","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"base_clause","named":true}]}},"intersection_type":{"type":"intersection_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"named_type","named":true},{"type":"optional_type","named":true},{"type":"primitive_type","named":true}]}},"list_literal":{"type":"list_literal","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"by_ref","named":true},{"type":"dynamic_variable_name","named":true},{"type":"expression","named":true},{"type":"function_call_expression","named":true},{"type":"list_literal","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}},"match_block":{"type":"match_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"match_conditional_expression","named":true},{"type":"match_default_expression","named":true}]}},"match_condition_list":{"type":"match_condition_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true}]}},"match_conditional_expression":{"type":"match_conditional_expression","named":true,"fields":{"conditional_expressions":{"multiple":false,"required":true,"types":[{"type":"match_condition_list","named":true}]},"return_expression":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"match_default_expression":{"type":"match_default_expression","named":true,"fields":{"return_expression":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"match_expression":{"type":"match_expression","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"match_block","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"member_access_expression":{"type":"member_access_expression","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"expression","named":true},{"type":"name","named":true},{"type":"variable_name","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"array_creation_expression","named":true},{"type":"cast_expression","named":true},{"type":"class_constant_access_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"encapsed_string","named":true},{"type":"function_call_expression","named":true},{"type":"heredoc","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nowdoc","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}}},"member_call_expression":{"type":"member_call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"arguments","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"expression","named":true},{"type":"name","named":true},{"type":"variable_name","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"array_creation_expression","named":true},{"type":"cast_expression","named":true},{"type":"class_constant_access_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"encapsed_string","named":true},{"type":"function_call_expression","named":true},{"type":"heredoc","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nowdoc","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}}},"method_declaration":{"type":"method_declaration","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":false,"types":[{"type":"compound_statement","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]},"parameters":{"multiple":false,"required":true,"types":[{"type":"formal_parameters","named":true}]},"return_type":{"multiple":false,"required":false,"types":[{"type":"bottom_type","named":true},{"type":"type","named":true}]}},"children":{"multiple":true,"required":false,"types":[{"type":"abstract_modifier","named":true},{"type":"final_modifier","named":true},{"type":"readonly_modifier","named":true},{"type":"reference_modifier","named":true},{"type":"static_modifier","named":true},{"type":"var_modifier","named":true},{"type":"visibility_modifier","named":true}]}},"name":{"type":"name","named":true,"fields":{}},"named_label_statement":{"type":"named_label_statement","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}},"named_type":{"type":"named_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"name","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true}]}},"namespace_definition":{"type":"namespace_definition","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"compound_statement","named":true}]},"name":{"multiple":false,"required":false,"types":[{"type":"namespace_name","named":true}]}}},"namespace_name":{"type":"namespace_name","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"name","named":true}]}},"namespace_use_clause":{"type":"namespace_use_clause","named":true,"fields":{"alias":{"multiple":false,"required":false,"types":[{"type":"name","named":true}]},"type":{"multiple":false,"required":false,"types":[]}},"children":{"multiple":false,"required":true,"types":[{"type":"name","named":true},{"type":"qualified_name","named":true}]}},"namespace_use_declaration":{"type":"namespace_use_declaration","named":true,"fields":{"body":{"multiple":false,"required":false,"types":[{"type":"namespace_use_group","named":true}]},"type":{"multiple":false,"required":false,"types":[]}},"children":{"multiple":true,"required":true,"types":[{"type":"namespace_name","named":true},{"type":"namespace_use_clause","named":true}]}},"namespace_use_group":{"type":"namespace_use_group","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"namespace_use_clause","named":true}]}},"nowdoc":{"type":"nowdoc","named":true,"fields":{"end_tag":{"multiple":false,"required":true,"types":[{"type":"heredoc_end","named":true}]},"identifier":{"multiple":false,"required":true,"types":[{"type":"heredoc_start","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"nowdoc_body","named":true}]}}},"nowdoc_body":{"type":"nowdoc_body","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"nowdoc_string","named":true}]}},"null":{"type":"null","named":true,"fields":{}},"nullsafe_member_access_expression":{"type":"nullsafe_member_access_expression","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"expression","named":true},{"type":"name","named":true},{"type":"variable_name","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"array_creation_expression","named":true},{"type":"cast_expression","named":true},{"type":"class_constant_access_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"encapsed_string","named":true},{"type":"function_call_expression","named":true},{"type":"heredoc","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nowdoc","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}}},"nullsafe_member_call_expression":{"type":"nullsafe_member_call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"arguments","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"expression","named":true},{"type":"name","named":true},{"type":"variable_name","named":true}]},"object":{"multiple":false,"required":true,"types":[{"type":"array_creation_expression","named":true},{"type":"cast_expression","named":true},{"type":"class_constant_access_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"encapsed_string","named":true},{"type":"function_call_expression","named":true},{"type":"heredoc","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nowdoc","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}}},"object_creation_expression":{"type":"object_creation_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"anonymous_class","named":true},{"type":"arguments","named":true},{"type":"dynamic_variable_name","named":true},{"type":"member_access_expression","named":true},{"type":"name","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}},"optional_type":{"type":"optional_type","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"named_type","named":true},{"type":"primitive_type","named":true}]}},"pair":{"type":"pair","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"by_ref","named":true},{"type":"expression","named":true},{"type":"list_literal","named":true}]}},"parenthesized_expression":{"type":"parenthesized_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"primitive_type":{"type":"primitive_type","named":true,"fields":{}},"print_intrinsic":{"type":"print_intrinsic","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"program":{"type":"program","named":true,"root":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"php_tag","named":true},{"type":"statement","named":true}]}},"property_declaration":{"type":"property_declaration","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"abstract_modifier","named":true},{"type":"final_modifier","named":true},{"type":"property_element","named":true},{"type":"property_hook_list","named":true},{"type":"readonly_modifier","named":true},{"type":"static_modifier","named":true},{"type":"var_modifier","named":true},{"type":"visibility_modifier","named":true}]}},"property_element":{"type":"property_element","named":true,"fields":{"default_value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"variable_name","named":true}]}}},"property_hook":{"type":"property_hook","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":false,"types":[{"type":"compound_statement","named":true},{"type":"expression","named":true}]},"final":{"multiple":false,"required":false,"types":[{"type":"final_modifier","named":true}]},"parameters":{"multiple":false,"required":false,"types":[{"type":"formal_parameters","named":true}]},"reference_modifier":{"multiple":false,"required":false,"types":[{"type":"reference_modifier","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}},"property_hook_list":{"type":"property_hook_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"property_hook","named":true}]}},"property_promotion_parameter":{"type":"property_promotion_parameter","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"default_value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"by_ref","named":true},{"type":"variable_name","named":true}]},"readonly":{"multiple":false,"required":false,"types":[{"type":"readonly_modifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]},"visibility":{"multiple":false,"required":true,"types":[{"type":"visibility_modifier","named":true}]}},"children":{"multiple":false,"required":false,"types":[{"type":"property_hook_list","named":true}]}},"qualified_name":{"type":"qualified_name","named":true,"fields":{"prefix":{"multiple":true,"required":true,"types":[{"type":"namespace_name","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}},"readonly_modifier":{"type":"readonly_modifier","named":true,"fields":{}},"reference_assignment_expression":{"type":"reference_assignment_expression","named":true,"fields":{"left":{"multiple":false,"required":true,"types":[{"type":"cast_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"function_call_expression","named":true},{"type":"list_literal","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]},"right":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}}},"reference_modifier":{"type":"reference_modifier","named":true,"fields":{}},"relative_name":{"type":"relative_name","named":true,"fields":{"prefix":{"multiple":true,"required":true,"types":[{"type":"namespace_name","named":true}]}},"children":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}},"relative_scope":{"type":"relative_scope","named":true,"fields":{}},"require_expression":{"type":"require_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"require_once_expression":{"type":"require_once_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"return_statement":{"type":"return_statement","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}},"scoped_call_expression":{"type":"scoped_call_expression","named":true,"fields":{"arguments":{"multiple":false,"required":true,"types":[{"type":"arguments","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"expression","named":true},{"type":"name","named":true},{"type":"variable_name","named":true}]},"scope":{"multiple":false,"required":true,"types":[{"type":"array_creation_expression","named":true},{"type":"cast_expression","named":true},{"type":"class_constant_access_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"encapsed_string","named":true},{"type":"function_call_expression","named":true},{"type":"heredoc","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nowdoc","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"relative_scope","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}}},"scoped_property_access_expression":{"type":"scoped_property_access_expression","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"dynamic_variable_name","named":true},{"type":"variable_name","named":true}]},"scope":{"multiple":false,"required":true,"types":[{"type":"array_creation_expression","named":true},{"type":"cast_expression","named":true},{"type":"class_constant_access_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"encapsed_string","named":true},{"type":"function_call_expression","named":true},{"type":"heredoc","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nowdoc","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"relative_scope","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}}},"sequence_expression":{"type":"sequence_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"expression","named":true},{"type":"sequence_expression","named":true}]}},"shell_command_expression":{"type":"shell_command_expression","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"dynamic_variable_name","named":true},{"type":"escape_sequence","named":true},{"type":"expression","named":true},{"type":"member_access_expression","named":true},{"type":"string_content","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}},"simple_parameter":{"type":"simple_parameter","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"default_value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"variable_name","named":true}]},"reference_modifier":{"multiple":false,"required":false,"types":[{"type":"reference_modifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}}},"static_modifier":{"type":"static_modifier","named":true,"fields":{}},"static_variable_declaration":{"type":"static_variable_declaration","named":true,"fields":{"name":{"multiple":false,"required":true,"types":[{"type":"variable_name","named":true}]},"value":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]}}},"string":{"type":"string","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"escape_sequence","named":true},{"type":"string_content","named":true}]}},"string_content":{"type":"string_content","named":true,"fields":{}},"subscript_expression":{"type":"subscript_expression","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"array_creation_expression","named":true},{"type":"class_constant_access_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"encapsed_string","named":true},{"type":"expression","named":true},{"type":"function_call_expression","named":true},{"type":"heredoc","named":true},{"type":"integer","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"name","named":true},{"type":"nowdoc","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"object_creation_expression","named":true},{"type":"parenthesized_expression","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"string","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}},"switch_block":{"type":"switch_block","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"case_statement","named":true},{"type":"default_statement","named":true}]}},"switch_statement":{"type":"switch_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"switch_block","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"throw_expression":{"type":"throw_expression","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"trait_declaration":{"type":"trait_declaration","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"body":{"multiple":false,"required":true,"types":[{"type":"declaration_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}}},"try_statement":{"type":"try_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"compound_statement","named":true}]}},"children":{"multiple":true,"required":true,"types":[{"type":"catch_clause","named":true},{"type":"finally_clause","named":true}]}},"type_list":{"type":"type_list","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"named_type","named":true}]}},"unary_op_expression":{"type":"unary_op_expression","named":true,"fields":{"argument":{"multiple":false,"required":false,"types":[{"type":"expression","named":true}]},"operator":{"multiple":false,"required":false,"types":[]}},"children":{"multiple":false,"required":false,"types":[{"type":"integer","named":true}]}},"union_type":{"type":"union_type","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"named_type","named":true},{"type":"optional_type","named":true},{"type":"primitive_type","named":true}]}},"unset_statement":{"type":"unset_statement","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"cast_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"function_call_expression","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]}},"update_expression":{"type":"update_expression","named":true,"fields":{"argument":{"multiple":false,"required":true,"types":[{"type":"cast_expression","named":true},{"type":"dynamic_variable_name","named":true},{"type":"function_call_expression","named":true},{"type":"member_access_expression","named":true},{"type":"member_call_expression","named":true},{"type":"nullsafe_member_access_expression","named":true},{"type":"nullsafe_member_call_expression","named":true},{"type":"scoped_call_expression","named":true},{"type":"scoped_property_access_expression","named":true},{"type":"subscript_expression","named":true},{"type":"variable_name","named":true}]},"operator":{"multiple":false,"required":true,"types":[]}}},"use_as_clause":{"type":"use_as_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"class_constant_access_expression","named":true},{"type":"name","named":true},{"type":"visibility_modifier","named":true}]}},"use_declaration":{"type":"use_declaration","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"name","named":true},{"type":"qualified_name","named":true},{"type":"relative_name","named":true},{"type":"use_list","named":true}]}},"use_instead_of_clause":{"type":"use_instead_of_clause","named":true,"fields":{},"children":{"multiple":true,"required":true,"types":[{"type":"class_constant_access_expression","named":true},{"type":"name","named":true}]}},"use_list":{"type":"use_list","named":true,"fields":{},"children":{"multiple":true,"required":false,"types":[{"type":"use_as_clause","named":true},{"type":"use_instead_of_clause","named":true}]}},"variable_name":{"type":"variable_name","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"name","named":true}]}},"variadic_parameter":{"type":"variadic_parameter","named":true,"fields":{"attributes":{"multiple":false,"required":false,"types":[{"type":"attribute_list","named":true}]},"name":{"multiple":false,"required":true,"types":[{"type":"variable_name","named":true}]},"reference_modifier":{"multiple":false,"required":false,"types":[{"type":"reference_modifier","named":true}]},"type":{"multiple":false,"required":false,"types":[{"type":"type","named":true}]}}},"variadic_placeholder":{"type":"variadic_placeholder","named":true,"fields":{}},"variadic_unpacking":{"type":"variadic_unpacking","named":true,"fields":{},"children":{"multiple":false,"required":true,"types":[{"type":"expression","named":true}]}},"visibility_modifier":{"type":"visibility_modifier","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"operation","named":true}]}},"while_statement":{"type":"while_statement","named":true,"fields":{"body":{"multiple":false,"required":true,"types":[{"type":"colon_block","named":true},{"type":"statement","named":true}]},"condition":{"multiple":false,"required":true,"types":[{"type":"parenthesized_expression","named":true}]}}},"yield_expression":{"type":"yield_expression","named":true,"fields":{},"children":{"multiple":false,"required":false,"types":[{"type":"array_element_initializer","named":true},{"type":"expression","named":true}]}},"bottom_type":{"type":"bottom_type","named":true},"comment":{"type":"comment","named":true},"escape_sequence":{"type":"escape_sequence","named":true},"float":{"type":"float","named":true},"heredoc_end":{"type":"heredoc_end","named":true},"heredoc_start":{"type":"heredoc_start","named":true},"integer":{"type":"integer","named":true},"nowdoc_string":{"type":"nowdoc_string","named":true},"operation":{"type":"operation","named":true},"php_tag":{"type":"php_tag","named":true},"var_modifier":{"type":"var_modifier","named":true}};

// Builders: generated by crates/codemod-sandbox/scripts/generate-builders.mts
// from the grammar's node types and rules. Do not edit this part.
import type { BuilderExtras, Built, SgNode } from "../main.js";

/** Where the builders' types are kept: not a node kind. */
declare const builders: unique symbol;
/** The node types of the language, and the types of its `root.builder`. */
type Language = phpTypes & { readonly [builders]: Builders };
export default Language;

/** A node for a slot that takes `K`: one built for it, or one from the file. */
type Child<K extends string> = Built<K> | SgNode<Language>;
/** A built leaf, which a slot that takes a leaf accepts: a string fills it too. */
type Leaf = Built<
  | "abstract_modifier"
  | "boolean"
  | "cast_type"
  | "empty_statement"
  | "final_modifier"
  | "name"
  | "null"
  | "primitive_type"
  | "readonly_modifier"
  | "reference_modifier"
  | "relative_scope"
  | "static_modifier"
  | "string_content"
  | "variadic_placeholder"
  | "bottom_type"
  | "comment"
  | "escape_sequence"
  | "float"
  | "heredoc_end"
  | "heredoc_start"
  | "integer"
  | "nowdoc_string"
  | "operation"
  | "php_end_tag"
  | "php_tag"
  | "var_modifier"
>;
/** One of a field's values, or a list of them. */
type Many<T> = T | T[];

/** The kinds each supertype stands for. */
export declare namespace Kind {
  /** `expression`: `assignment_expression`, `augmented_assignment_expression`, `binary_expression`, `cast_expression`, `clone_expression`, `conditional_expression`, … */
  export type Expression =
    | "assignment_expression"
    | "augmented_assignment_expression"
    | "binary_expression"
    | "cast_expression"
    | "clone_expression"
    | "conditional_expression"
    | "error_suppression_expression"
    | "include_expression"
    | "include_once_expression"
    | "match_expression"
    | Kind.PrimaryExpression
    | "reference_assignment_expression"
    | "require_expression"
    | "require_once_expression"
    | "unary_op_expression"
    | "yield_expression";
  /** `literal`: `boolean`, `encapsed_string`, `float`, `heredoc`, `integer`, `nowdoc`, … */
  export type Literal =
    | "boolean"
    | "encapsed_string"
    | "float"
    | "heredoc"
    | "integer"
    | "nowdoc"
    | "null"
    | "string";
  /** `primary_expression`: `anonymous_function`, `array_creation_expression`, `arrow_function`, `cast_expression`, `class_constant_access_expression`, `dynamic_variable_name`, … */
  export type PrimaryExpression =
    | "anonymous_function"
    | "array_creation_expression"
    | "arrow_function"
    | "cast_expression"
    | "class_constant_access_expression"
    | "dynamic_variable_name"
    | "function_call_expression"
    | Kind.Literal
    | "member_access_expression"
    | "member_call_expression"
    | "name"
    | "nullsafe_member_access_expression"
    | "nullsafe_member_call_expression"
    | "object_creation_expression"
    | "parenthesized_expression"
    | "print_intrinsic"
    | "qualified_name"
    | "relative_name"
    | "scoped_call_expression"
    | "scoped_property_access_expression"
    | "shell_command_expression"
    | "subscript_expression"
    | "throw_expression"
    | "update_expression"
    | "variable_name";
  /** `statement`: `break_statement`, `class_declaration`, `compound_statement`, `const_declaration`, `continue_statement`, `declare_statement`, … */
  export type Statement =
    | "break_statement"
    | "class_declaration"
    | "compound_statement"
    | "const_declaration"
    | "continue_statement"
    | "declare_statement"
    | "do_statement"
    | "echo_statement"
    | "empty_statement"
    | "enum_declaration"
    | "exit_statement"
    | "expression_statement"
    | "for_statement"
    | "foreach_statement"
    | "function_definition"
    | "function_static_declaration"
    | "global_declaration"
    | "goto_statement"
    | "if_statement"
    | "interface_declaration"
    | "named_label_statement"
    | "namespace_definition"
    | "namespace_use_declaration"
    | "return_statement"
    | "switch_statement"
    | "trait_declaration"
    | "try_statement"
    | "unset_statement"
    | "while_statement";
  /** `type`: `disjunctive_normal_form_type`, `intersection_type`, `named_type`, `optional_type`, `primitive_type`, `union_type` */
  export type Type =
    | "disjunctive_normal_form_type"
    | "intersection_type"
    | "named_type"
    | "optional_type"
    | "primitive_type"
    | "union_type";
}

/** The input each builder takes. */
export declare namespace Input {
  /**
   * The input of `b.anonymousClass()`: a `anonymous_class`.
   *
   * ```text
   * [‹attributes›] [(var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)…] class [ar…
   * ```
   */
  export interface AnonymousClass {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** The children, in order. Each is one of `abstract_modifier`, `arguments`, `base_clause`, `class_interface_clause`, `final_modifier`, `readonly_modifier`, … */
    children?: (
      | Child<
          | "abstract_modifier"
          | "arguments"
          | "base_clause"
          | "class_interface_clause"
          | "final_modifier"
          | "readonly_modifier"
          | "static_modifier"
          | "var_modifier"
          | "visibility_modifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.anonymousFunction()`: a `anonymous_function`.
   *
   * ```text
   * [‹attributes›] [‹staticModifier›] function [‹referenceModifier›] ‹parameters› [anonymous_function_use_clause] [: ‹returnType›] ‹body›
   * ```
   */
  export interface AnonymousFunction {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** `reference_modifier` */
    referenceModifier?: Child<"reference_modifier"> | Leaf | string;
    /** One of `bottom_type`, `type` */
    returnType?: Child<"bottom_type" | Kind.Type> | Leaf | string;
    /** `static_modifier` */
    staticModifier?: Child<"static_modifier"> | Leaf | string;
    /** The children, in order. Each is `anonymous_function_use_clause` */
    children?: Child<"anonymous_function_use_clause">[];
  }
  /**
   * The input of `b.anonymousFunctionUseClause()`: a `anonymous_function_use_clause`.
   *
   * ```text
   * use ( (by_ref | variable_name) [, (by_ref | variable_name)…] [,] )
   * ```
   */
  export interface AnonymousFunctionUseClause {
    /** The children, in order. Each is one of `by_ref`, `variable_name` */
    children: Child<"by_ref" | "variable_name">[];
  }
  /**
   * The input of `b.argument()`: a `argument`.
   *
   * ```text
   * [‹name› :] [‹referenceModifier›] (name | variadic_unpacking | expression)
   * ```
   */
  export interface Argument {
    /** `name` */
    name?: Child<"name"> | Leaf | string;
    /** `reference_modifier` */
    referenceModifier?: Child<"reference_modifier"> | Leaf | string;
    /** The children, in order. Each is one of `expression`, `name`, `variadic_unpacking` */
    children: (Child<Kind.Expression | "name" | "variadic_unpacking"> | Leaf | string)[];
  }
  /**
   * The input of `b.arguments()`: a `arguments`.
   *
   * ```text
   * ( [argument [, argument…] [,] | variadic_placeholder] )
   * ```
   */
  export interface Arguments {
    /** The children, in order. Each is one of `argument`, `variadic_placeholder` */
    children?: (Child<"argument" | "variadic_placeholder"> | Leaf | string)[];
  }
  /**
   * The input of `b.arrayCreationExpression()`: a `array_creation_expression`.
   *
   * ```text
   * (array ( [array_element_initializer [, array_element_initializer…]] [,] ) | [ [array_element_initializer [, array_element_initializer…]] [,…
   * ```
   */
  export interface ArrayCreationExpression {
    /** The children, in order. Each is `array_element_initializer` */
    children?: Child<"array_element_initializer">[];
    /** Prints the `array` keyword. */
    array?: boolean;
  }
  /**
   * The input of `b.arrayElementInitializer()`: a `array_element_initializer`.
   *
   * ```text
   * ((by_ref | expression) | expression => (by_ref | expression) | variadic_unpacking)
   * ```
   */
  export interface ArrayElementInitializer {
    /** The children, in order. Each is one of `by_ref`, `expression`, `variadic_unpacking` */
    children: (Child<"by_ref" | Kind.Expression | "variadic_unpacking"> | Leaf | string)[];
  }
  /**
   * The input of `b.arrowFunction()`: a `arrow_function`.
   *
   * ```text
   * [‹attributes›] [‹staticModifier›] fn [‹referenceModifier›] ‹parameters› [: ‹returnType›] => ‹body›
   * ```
   */
  export interface ArrowFunction {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `expression` */
    body: Child<Kind.Expression> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** `reference_modifier` */
    referenceModifier?: Child<"reference_modifier"> | Leaf | string;
    /** One of `bottom_type`, `type` */
    returnType?: Child<"bottom_type" | Kind.Type> | Leaf | string;
    /** `static_modifier` */
    staticModifier?: Child<"static_modifier"> | Leaf | string;
  }
  /**
   * The input of `b.assignmentExpression()`: a `assignment_expression`.
   *
   * ```text
   * ‹left› = ‹right›
   * ```
   */
  export interface AssignmentExpression {
    /** One of `cast_expression`, `dynamic_variable_name`, `function_call_expression`, `list_literal`, `member_access_expression`, `member_call_expression`, … */
    left: Child<
      | "cast_expression"
      | "dynamic_variable_name"
      | "function_call_expression"
      | "list_literal"
      | "member_access_expression"
      | "member_call_expression"
      | "nullsafe_member_access_expression"
      | "nullsafe_member_call_expression"
      | "scoped_call_expression"
      | "scoped_property_access_expression"
      | "subscript_expression"
      | "variable_name"
    >;
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.attribute()`: a `attribute`.
   *
   * ```text
   * (name | qualified_name | relative_name) [‹parameters›]
   * ```
   */
  export interface Attribute {
    /** `arguments`. Leave it out for an empty `arguments`. */
    parameters?: Child<"arguments">;
    /** The children, in order. Each is one of `name`, `qualified_name`, `relative_name` */
    children: (Child<"name" | "qualified_name" | "relative_name"> | Leaf | string)[];
  }
  /**
   * The input of `b.attributeGroup()`: a `attribute_group`.
   *
   * ```text
   * #[ attribute [, attribute…] [,] ]
   * ```
   */
  export interface AttributeGroup {
    /** The children, in order. Each is `attribute` */
    children: Child<"attribute">[];
  }
  /**
   * The input of `b.attributeList()`: a `attribute_list`.
   *
   * ```text
   * attribute_group…
   * ```
   */
  export interface AttributeList {
    /** The children, in order. Each is `attribute_group` */
    children: Child<"attribute_group">[];
  }
  /**
   * The input of `b.augmentedAssignmentExpression()`: a `augmented_assignment_expression`.
   *
   * ```text
   * ‹left› ‹operator› ‹right›
   * ```
   */
  export interface AugmentedAssignmentExpression {
    /** One of `cast_expression`, `dynamic_variable_name`, `function_call_expression`, `member_access_expression`, `member_call_expression`, `nullsafe_member_access_expression`, … */
    left: Child<
      | "cast_expression"
      | "dynamic_variable_name"
      | "function_call_expression"
      | "member_access_expression"
      | "member_call_expression"
      | "nullsafe_member_access_expression"
      | "nullsafe_member_call_expression"
      | "scoped_call_expression"
      | "scoped_property_access_expression"
      | "subscript_expression"
      | "variable_name"
    >;
    /** `%=`, `&=`, `**=`, `*=`, `+=`, `-=`, … */
    operator:
      | "%="
      | "&="
      | "**="
      | "*="
      | "+="
      | "-="
      | ".="
      | "/="
      | "<<="
      | ">>="
      | "??="
      | "^="
      | "|=";
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.baseClause()`: a `base_clause`.
   *
   * ```text
   * extends (name | qualified_name | relative_name) [, (name | qualified_name | relative_name)…]
   * ```
   */
  export interface BaseClause {
    /** The children, in order. Each is one of `name`, `qualified_name`, `relative_name` */
    children: (Child<"name" | "qualified_name" | "relative_name"> | Leaf | string)[];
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
      | "."
      | "/"
      | "<"
      | "<<"
      | "<="
      | "<=>"
      | "<>"
      | "=="
      | "==="
      | ">"
      | ">="
      | ">>"
      | "??"
      | "^"
      | "and"
      | "instanceof"
      | "or"
      | "xor"
      | "|"
      | "|>"
      | "||";
    /** One of `dynamic_variable_name`, `expression`, `member_access_expression`, `name`, `nullsafe_member_access_expression`, `parenthesized_expression`, … */
    right:
      | Child<
          | "dynamic_variable_name"
          | Kind.Expression
          | "member_access_expression"
          | "name"
          | "nullsafe_member_access_expression"
          | "parenthesized_expression"
          | "qualified_name"
          | "relative_name"
          | "scoped_property_access_expression"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.breakStatement()`: a `break_statement`.
   *
   * ```text
   * break [expression] ;
   * ```
   */
  export interface BreakStatement {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.byRef()`: a `by_ref`.
   *
   * ```text
   * & (cast_expression | ((variable_name | dynamic_variable_name) | subscript_expression | member_access_expression | nullsafe_member_access_ex…
   * ```
   */
  export interface ByRef {
    /** The children, in order. Each is one of `cast_expression`, `dynamic_variable_name`, `function_call_expression`, `member_access_expression`, `member_call_expression`, `nullsafe_member_access_expression`, … */
    children: Child<
      | "cast_expression"
      | "dynamic_variable_name"
      | "function_call_expression"
      | "member_access_expression"
      | "member_call_expression"
      | "nullsafe_member_access_expression"
      | "nullsafe_member_call_expression"
      | "scoped_call_expression"
      | "scoped_property_access_expression"
      | "subscript_expression"
      | "variable_name"
    >[];
  }
  /**
   * The input of `b.caseStatement()`: a `case_statement`.
   *
   * ```text
   * case ‹value› (: | ;) [statement…]
   * ```
   */
  export interface CaseStatement {
    /** `expression` */
    value: Child<Kind.Expression> | Leaf | string;
    /** The children, in order. Each is `statement` */
    children?: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.castExpression()`: a `cast_expression`.
   *
   * ```text
   * ( ‹type› ) ‹value›
   * ```
   */
  export interface CastExpression {
    /** `cast_type` */
    type: Child<"cast_type"> | Leaf | string;
    /** One of `clone_expression`, `error_suppression_expression`, `include_expression`, `include_once_expression`, `primary_expression`, `unary_op_expression` */
    value:
      | Child<
          | "clone_expression"
          | "error_suppression_expression"
          | "include_expression"
          | "include_once_expression"
          | Kind.PrimaryExpression
          | "unary_op_expression"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.catchClause()`: a `catch_clause`.
   *
   * ```text
   * catch ( ‹type› [‹name›] ) ‹body›
   * ```
   */
  export interface CatchClause {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** `variable_name` */
    name?: Child<"variable_name">;
    /** `type_list` */
    type: Child<"type_list">;
  }
  /**
   * The input of `b.classConstantAccessExpression()`: a `class_constant_access_expression`.
   *
   * ```text
   * (relative_scope | (name | qualified_name | relative_name) | ((cast_expression | (subscript_expression | member_access_expression | nullsafe…
   * ```
   */
  export interface ClassConstantAccessExpression {
    /** The children, in order. Each is one of `array_creation_expression`, `cast_expression`, `class_constant_access_expression`, `dynamic_variable_name`, `encapsed_string`, `function_call_expression`, … */
    children: (
      | Child<
          | "array_creation_expression"
          | "cast_expression"
          | "class_constant_access_expression"
          | "dynamic_variable_name"
          | "encapsed_string"
          | "function_call_expression"
          | "heredoc"
          | "member_access_expression"
          | "member_call_expression"
          | "name"
          | "nowdoc"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "qualified_name"
          | "relative_name"
          | "relative_scope"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "string"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.classDeclaration()`: a `class_declaration`.
   *
   * ```text
   * [‹attributes›] [(var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)…] class ‹na…
   * ```
   */
  export interface ClassDeclaration {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** `name` */
    name: Child<"name"> | Leaf | string;
    /** The children, in order. Each is one of `abstract_modifier`, `base_clause`, `class_interface_clause`, `final_modifier`, `readonly_modifier`, `static_modifier`, … */
    children?: (
      | Child<
          | "abstract_modifier"
          | "base_clause"
          | "class_interface_clause"
          | "final_modifier"
          | "readonly_modifier"
          | "static_modifier"
          | "var_modifier"
          | "visibility_modifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.classInterfaceClause()`: a `class_interface_clause`.
   *
   * ```text
   * implements (name | qualified_name | relative_name) [, (name | qualified_name | relative_name)…]
   * ```
   */
  export interface ClassInterfaceClause {
    /** The children, in order. Each is one of `name`, `qualified_name`, `relative_name` */
    children: (Child<"name" | "qualified_name" | "relative_name"> | Leaf | string)[];
  }
  /**
   * The input of `b.cloneExpression()`: a `clone_expression`.
   *
   * ```text
   * clone primary_expression
   * ```
   */
  export interface CloneExpression {
    /** The children, in order. Each is `primary_expression` */
    children: (Child<Kind.PrimaryExpression> | Leaf | string)[];
  }
  /**
   * The input of `b.colonBlock()`: a `colon_block`.
   *
   * ```text
   * : [statement…]
   * ```
   */
  export interface ColonBlock {
    /** The children, in order. Each is `statement` */
    children?: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.compoundStatement()`: a `compound_statement`.
   *
   * ```text
   * { [statement…] }
   * ```
   */
  export interface CompoundStatement {
    /** The children, in order. Each is `statement` */
    children?: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.conditionalExpression()`: a `conditional_expression`.
   *
   * ```text
   * ‹condition› ? [‹body›] : ‹alternative›
   * ```
   */
  export interface ConditionalExpression {
    /** `expression` */
    alternative: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    body?: Child<Kind.Expression> | Leaf | string;
    /** `expression` */
    condition: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.constDeclaration()`: a `const_declaration`.
   *
   * ```text
   * [‹attributes›] [(var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)…] const [‹t…
   * ```
   */
  export interface ConstDeclaration {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `abstract_modifier`, `const_element`, `final_modifier`, `readonly_modifier`, `static_modifier`, `var_modifier`, … */
    children: (
      | Child<
          | "abstract_modifier"
          | "const_element"
          | "final_modifier"
          | "readonly_modifier"
          | "static_modifier"
          | "var_modifier"
          | "visibility_modifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.constElement()`: a `const_element`.
   *
   * ```text
   * name = expression
   * ```
   */
  export interface ConstElement {
    /** The children, in order. Each is one of `expression`, `name` */
    children: (Child<Kind.Expression | "name"> | Leaf | string)[];
  }
  /**
   * The input of `b.continueStatement()`: a `continue_statement`.
   *
   * ```text
   * continue [expression] ;
   * ```
   */
  export interface ContinueStatement {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.declarationList()`: a `declaration_list`.
   *
   * ```text
   * { [(const_declaration | property_declaration | method_declaration | use_declaration)…] }
   * ```
   */
  export interface DeclarationList {
    /** The children, in order. Each is one of `const_declaration`, `method_declaration`, `property_declaration`, `use_declaration` */
    children?: Child<
      "const_declaration" | "method_declaration" | "property_declaration" | "use_declaration"
    >[];
  }
  /**
   * The input of `b.declareDirective()`: a `declare_directive`.
   *
   * ```text
   * (ticks | encoding | strict_types) = literal
   * ```
   */
  export interface DeclareDirective {
    /** The children, in order. Each is `literal` */
    children: (Child<Kind.Literal> | Leaf | string)[];
    /** Prints the `encoding` keyword. */
    encoding?: boolean;
    /** Prints the `strict_types` keyword. */
    strict_types?: boolean;
    /** Prints the `ticks` keyword. */
    ticks?: boolean;
  }
  /**
   * The input of `b.declareStatement()`: a `declare_statement`.
   *
   * ```text
   * declare ( declare_directive ) (statement | ; | : [statement…] enddeclare ;)
   * ```
   */
  export interface DeclareStatement {
    /** The children, in order. Each is one of `declare_directive`, `statement` */
    children: (Child<"declare_directive" | Kind.Statement> | Leaf | string)[];
    /** Prints the `enddeclare` keyword. */
    enddeclare?: boolean;
  }
  /**
   * The input of `b.defaultStatement()`: a `default_statement`.
   *
   * ```text
   * default (: | ;) [statement…]
   * ```
   */
  export interface DefaultStatement {
    /** The children, in order. Each is `statement` */
    children?: (Child<Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.disjunctiveNormalFormType()`: a `disjunctive_normal_form_type`.
   *
   * ```text
   * (( intersection_type ) | (optional_type | named_type | primitive_type)) [| (( intersection_type ) | (optional_type | named_type | primitive…
   * ```
   */
  export interface DisjunctiveNormalFormType {
    /** The children, in order. Each is one of `intersection_type`, `named_type`, `optional_type`, `primitive_type` */
    children: (
      | Child<"intersection_type" | "named_type" | "optional_type" | "primitive_type">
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
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.dynamicVariableName()`: a `dynamic_variable_name`.
   *
   * ```text
   * ($ (variable_name | dynamic_variable_name) | $ { expression })
   * ```
   */
  export interface DynamicVariableName {
    /** The children, in order. Each is one of `dynamic_variable_name`, `expression`, `variable_name` */
    children: (
      | Child<"dynamic_variable_name" | Kind.Expression | "variable_name">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.echoStatement()`: a `echo_statement`.
   *
   * ```text
   * echo (expression | sequence_expression) ;
   * ```
   */
  export interface EchoStatement {
    /** The children, in order. Each is one of `expression`, `sequence_expression` */
    children: (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[];
  }
  /**
   * The input of `b.elseClause()`: a `else_clause`.
   *
   * ```text
   * else ‹body›
   * ```
   */
  export interface ElseClause {
    /** One of `colon_block`, `statement` */
    body: Child<"colon_block" | Kind.Statement> | Leaf | string;
  }
  /**
   * The input of `b.elseIfClause()`: a `else_if_clause`.
   *
   * ```text
   * elseif ‹condition› ‹body›
   * ```
   */
  export interface ElseIfClause {
    /** One of `colon_block`, `statement` */
    body: Child<"colon_block" | Kind.Statement> | Leaf | string;
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.encapsedString()`: a `encapsed_string`.
   *
   * ```text
   * (‹text› | ") [(escape_sequence | variable_name string_content | string_content | (member_access_expression | (variable_name | dynamic_varia…
   * ```
   */
  export interface EncapsedString {
    /** The children, in order. Each is one of `dynamic_variable_name`, `escape_sequence`, `expression`, `member_access_expression`, `string_content`, `subscript_expression`, … */
    children?: (
      | Child<
          | "dynamic_variable_name"
          | "escape_sequence"
          | Kind.Expression
          | "member_access_expression"
          | "string_content"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.enumCase()`: a `enum_case`.
   *
   * ```text
   * [‹attributes›] case ‹name› [= ‹value›] ;
   * ```
   */
  export interface EnumCase {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `name` */
    name: Child<"name"> | Leaf | string;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.enumDeclaration()`: a `enum_declaration`.
   *
   * ```text
   * [‹attributes›] enum ‹name› [: primitive_type] [class_interface_clause] ‹body›
   * ```
   */
  export interface EnumDeclaration {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `enum_declaration_list`. Leave it out for an empty `enum_declaration_list`. */
    body?: Child<"enum_declaration_list">;
    /** `name` */
    name: Child<"name"> | Leaf | string;
    /** The children, in order. Each is one of `class_interface_clause`, `primitive_type` */
    children?: (Child<"class_interface_clause" | "primitive_type"> | Leaf | string)[];
  }
  /**
   * The input of `b.enumDeclarationList()`: a `enum_declaration_list`.
   *
   * ```text
   * { [(const_declaration | enum_case | method_declaration | use_declaration)…] }
   * ```
   */
  export interface EnumDeclarationList {
    /** The children, in order. Each is one of `const_declaration`, `enum_case`, `method_declaration`, `use_declaration` */
    children?: Child<
      "const_declaration" | "enum_case" | "method_declaration" | "use_declaration"
    >[];
  }
  /**
   * The input of `b.errorSuppressionExpression()`: a `error_suppression_expression`.
   *
   * ```text
   * @ expression
   * ```
   */
  export interface ErrorSuppressionExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.exitStatement()`: a `exit_statement`.
   *
   * ```text
   * exit [ [expression] ] ;
   * ```
   */
  export interface ExitStatement {
    /** The children, in order. Each is `expression` */
    children?: (Child<Kind.Expression> | Leaf | string)[];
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
   * The input of `b.finallyClause()`: a `finally_clause`.
   *
   * ```text
   * finally ‹body›
   * ```
   */
  export interface FinallyClause {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
  }
  /**
   * The input of `b.forStatement()`: a `for_statement`.
   *
   * ```text
   * for ( [‹initialize›] ; [‹condition›] ; [‹update›] ) (; | ‹body› | : ‹body› endfor ;)
   * ```
   */
  export interface ForStatement {
    /** `statement` */
    body?: Many<Child<Kind.Statement> | Leaf | string>;
    /** One of `expression`, `sequence_expression` */
    condition?: Child<Kind.Expression | "sequence_expression"> | Leaf | string;
    /** One of `expression`, `sequence_expression` */
    initialize?: Child<Kind.Expression | "sequence_expression"> | Leaf | string;
    /** One of `expression`, `sequence_expression` */
    update?: Child<Kind.Expression | "sequence_expression"> | Leaf | string;
    /** Prints the `endfor` keyword. */
    endfor?: boolean;
  }
  /**
   * The input of `b.foreachStatement()`: a `foreach_statement`.
   *
   * ```text
   * foreach ( expression as (pair | (by_ref | expression | list_literal)) ) (; | ‹body› | ‹body› endforeach ;)
   * ```
   */
  export interface ForeachStatement {
    /** One of `colon_block`, `statement` */
    body?: Child<"colon_block" | Kind.Statement> | Leaf | string;
    /** The children, in order. Each is one of `by_ref`, `expression`, `list_literal`, `pair` */
    children: (Child<"by_ref" | Kind.Expression | "list_literal" | "pair"> | Leaf | string)[];
    /** Prints the `endforeach` keyword. */
    endforeach?: boolean;
  }
  /**
   * The input of `b.formalParameters()`: a `formal_parameters`.
   *
   * ```text
   * ( [(simple_parameter | variadic_parameter | property_promotion_parameter) [, (simple_parameter | variadic_parameter | property_promotion_pa…
   * ```
   */
  export interface FormalParameters {
    /** The children, in order. Each is one of `property_promotion_parameter`, `simple_parameter`, `variadic_parameter` */
    children?: Child<"property_promotion_parameter" | "simple_parameter" | "variadic_parameter">[];
  }
  /**
   * The input of `b.functionCallExpression()`: a `function_call_expression`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   */
  export interface FunctionCallExpression {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments">;
    /** One of `array_creation_expression`, `dynamic_variable_name`, `encapsed_string`, `function_call_expression`, `heredoc`, `member_call_expression`, … */
    function:
      | Child<
          | "array_creation_expression"
          | "dynamic_variable_name"
          | "encapsed_string"
          | "function_call_expression"
          | "heredoc"
          | "member_call_expression"
          | "name"
          | "nowdoc"
          | "nullsafe_member_call_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "qualified_name"
          | "relative_name"
          | "scoped_call_expression"
          | "string"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.functionDefinition()`: a `function_definition`.
   *
   * ```text
   * [‹attributes›] function [reference_modifier] ‹name› ‹parameters› [: ‹returnType›] ‹body›
   * ```
   */
  export interface FunctionDefinition {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** `name` */
    name: Child<"name"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `bottom_type`, `type` */
    returnType?: Child<"bottom_type" | Kind.Type> | Leaf | string;
    /** The children, in order. Each is `reference_modifier` */
    children?: (Child<"reference_modifier"> | Leaf | string)[];
  }
  /**
   * The input of `b.functionStaticDeclaration()`: a `function_static_declaration`.
   *
   * ```text
   * static static_variable_declaration [, static_variable_declaration…] ;
   * ```
   */
  export interface FunctionStaticDeclaration {
    /** The children, in order. Each is `static_variable_declaration` */
    children: Child<"static_variable_declaration">[];
  }
  /**
   * The input of `b.globalDeclaration()`: a `global_declaration`.
   *
   * ```text
   * global (variable_name | dynamic_variable_name) [, (variable_name | dynamic_variable_name)…] ;
   * ```
   */
  export interface GlobalDeclaration {
    /** The children, in order. Each is one of `dynamic_variable_name`, `variable_name` */
    children: Child<"dynamic_variable_name" | "variable_name">[];
  }
  /**
   * The input of `b.gotoStatement()`: a `goto_statement`.
   *
   * ```text
   * goto name ;
   * ```
   */
  export interface GotoStatement {
    /** The children, in order. Each is `name` */
    children: (Child<"name"> | Leaf | string)[];
  }
  /**
   * The input of `b.heredoc()`: a `heredoc`.
   *
   * ```text
   * <<< ["] ‹identifier› ["] (‹value› ‹text› | [‹value›]) ‹endTag›
   * ```
   */
  export interface Heredoc {
    /** `heredoc_end` */
    endTag: Child<"heredoc_end"> | Leaf | string;
    /** `heredoc_start` */
    identifier: Child<"heredoc_start"> | Leaf | string;
    /** `heredoc_body` */
    value?: Child<"heredoc_body">;
  }
  /**
   * The input of `b.heredocBody()`: a `heredoc_body`.
   *
   * ```text
   * ‹text› [‹text›] (escape_sequence | variable_name string_content | string_content | (member_access_expression | (variable_name | dynamic_var…
   * ```
   */
  export interface HeredocBody {
    /** The children, in order. Each is one of `dynamic_variable_name`, `escape_sequence`, `expression`, `member_access_expression`, `string_content`, `subscript_expression`, … */
    children: (
      | Child<
          | "dynamic_variable_name"
          | "escape_sequence"
          | Kind.Expression
          | "member_access_expression"
          | "string_content"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.ifStatement()`: a `if_statement`.
   *
   * ```text
   * if ‹condition› (‹body› [‹alternative›…] [‹alternative›] | ‹body› [‹alternative›…] [‹alternative›] endif ;)
   * ```
   */
  export interface IfStatement {
    /** One of `else_clause`, `else_if_clause` */
    alternative?: Many<Child<"else_clause" | "else_if_clause">>;
    /** One of `colon_block`, `statement` */
    body: Child<"colon_block" | Kind.Statement> | Leaf | string;
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
    /** Prints the `endif` keyword. */
    endif?: boolean;
  }
  /**
   * The input of `b.includeExpression()`: a `include_expression`.
   *
   * ```text
   * include expression
   * ```
   */
  export interface IncludeExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.includeOnceExpression()`: a `include_once_expression`.
   *
   * ```text
   * include_once expression
   * ```
   */
  export interface IncludeOnceExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.interfaceDeclaration()`: a `interface_declaration`.
   *
   * ```text
   * [‹attributes›] interface ‹name› [base_clause] ‹body›
   * ```
   */
  export interface InterfaceDeclaration {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** `name` */
    name: Child<"name"> | Leaf | string;
    /** The children, in order. Each is `base_clause` */
    children?: Child<"base_clause">[];
  }
  /**
   * The input of `b.intersectionType()`: a `intersection_type`.
   *
   * ```text
   * (optional_type | named_type | primitive_type) [& (optional_type | named_type | primitive_type)…]
   * ```
   */
  export interface IntersectionType {
    /** The children, in order. Each is one of `named_type`, `optional_type`, `primitive_type` */
    children: (Child<"named_type" | "optional_type" | "primitive_type"> | Leaf | string)[];
  }
  /**
   * The input of `b.listLiteral()`: a `list_literal`.
   *
   * ```text
   * (list ( [list_literal | (cast_expression | ((variable_name | dynamic_variable_name) | subscript_expression | member_access_expression | nul…
   * ```
   */
  export interface ListLiteral {
    /** The children, in order. Each is one of `by_ref`, `dynamic_variable_name`, `expression`, `function_call_expression`, `list_literal`, `member_access_expression`, … */
    children?: (
      | Child<
          | "by_ref"
          | "dynamic_variable_name"
          | Kind.Expression
          | "function_call_expression"
          | "list_literal"
          | "member_access_expression"
          | "member_call_expression"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string
    )[];
    /** Prints the `list` keyword. */
    list?: boolean;
  }
  /**
   * The input of `b.matchBlock()`: a `match_block`.
   *
   * ```text
   * { [(match_conditional_expression | match_default_expression) [, (match_conditional_expression | match_default_expression)…]] [,] }
   * ```
   */
  export interface MatchBlock {
    /** The children, in order. Each is one of `match_conditional_expression`, `match_default_expression` */
    children?: Child<"match_conditional_expression" | "match_default_expression">[];
  }
  /**
   * The input of `b.matchConditionList()`: a `match_condition_list`.
   *
   * ```text
   * expression [, expression…] [,]
   * ```
   */
  export interface MatchConditionList {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.matchConditionalExpression()`: a `match_conditional_expression`.
   *
   * ```text
   * ‹conditionalExpressions› => ‹returnExpression›
   * ```
   */
  export interface MatchConditionalExpression {
    /** `match_condition_list` */
    conditionalExpressions: Child<"match_condition_list">;
    /** `expression` */
    returnExpression: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.matchDefaultExpression()`: a `match_default_expression`.
   *
   * ```text
   * default => ‹returnExpression›
   * ```
   */
  export interface MatchDefaultExpression {
    /** `expression` */
    returnExpression: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.matchExpression()`: a `match_expression`.
   *
   * ```text
   * match ‹condition› ‹body›
   * ```
   */
  export interface MatchExpression {
    /** `match_block`. Leave it out for an empty `match_block`. */
    body?: Child<"match_block">;
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.memberAccessExpression()`: a `member_access_expression`.
   *
   * ```text
   * ‹object› -> (‹name› | { ‹name› })
   * ```
   */
  export interface MemberAccessExpression {
    /** One of `dynamic_variable_name`, `expression`, `name`, `variable_name` */
    name:
      | Child<"dynamic_variable_name" | Kind.Expression | "name" | "variable_name">
      | Leaf
      | string;
    /** One of `array_creation_expression`, `cast_expression`, `class_constant_access_expression`, `dynamic_variable_name`, `encapsed_string`, `function_call_expression`, … */
    object:
      | Child<
          | "array_creation_expression"
          | "cast_expression"
          | "class_constant_access_expression"
          | "dynamic_variable_name"
          | "encapsed_string"
          | "function_call_expression"
          | "heredoc"
          | "member_access_expression"
          | "member_call_expression"
          | "name"
          | "nowdoc"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "qualified_name"
          | "relative_name"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "string"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.memberCallExpression()`: a `member_call_expression`.
   *
   * ```text
   * ‹object› -> (‹name› | { ‹name› }) ‹arguments›
   * ```
   */
  export interface MemberCallExpression {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments">;
    /** One of `dynamic_variable_name`, `expression`, `name`, `variable_name` */
    name:
      | Child<"dynamic_variable_name" | Kind.Expression | "name" | "variable_name">
      | Leaf
      | string;
    /** One of `array_creation_expression`, `cast_expression`, `class_constant_access_expression`, `dynamic_variable_name`, `encapsed_string`, `function_call_expression`, … */
    object:
      | Child<
          | "array_creation_expression"
          | "cast_expression"
          | "class_constant_access_expression"
          | "dynamic_variable_name"
          | "encapsed_string"
          | "function_call_expression"
          | "heredoc"
          | "member_access_expression"
          | "member_call_expression"
          | "name"
          | "nowdoc"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "qualified_name"
          | "relative_name"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "string"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.methodDeclaration()`: a `method_declaration`.
   *
   * ```text
   * [‹attributes›] [(var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)…] function …
   * ```
   */
  export interface MethodDeclaration {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** `name` */
    name: Child<"name"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** One of `bottom_type`, `type` */
    returnType?: Child<"bottom_type" | Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `abstract_modifier`, `final_modifier`, `readonly_modifier`, `reference_modifier`, `static_modifier`, `var_modifier`, … */
    children?: (
      | Child<
          | "abstract_modifier"
          | "final_modifier"
          | "readonly_modifier"
          | "reference_modifier"
          | "static_modifier"
          | "var_modifier"
          | "visibility_modifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.namedLabelStatement()`: a `named_label_statement`.
   *
   * ```text
   * name :
   * ```
   */
  export interface NamedLabelStatement {
    /** The children, in order. Each is `name` */
    children: (Child<"name"> | Leaf | string)[];
  }
  /**
   * The input of `b.namedType()`: a `named_type`.
   *
   * ```text
   * (name | qualified_name | relative_name)
   * ```
   */
  export interface NamedType {
    /** The children, in order. Each is one of `name`, `qualified_name`, `relative_name` */
    children: (Child<"name" | "qualified_name" | "relative_name"> | Leaf | string)[];
  }
  /**
   * The input of `b.namespaceDefinition()`: a `namespace_definition`.
   *
   * ```text
   * namespace (‹name› ; | [‹name›] ‹body›)
   * ```
   */
  export interface NamespaceDefinition {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** `namespace_name` */
    name?: Child<"namespace_name">;
  }
  /**
   * The input of `b.namespaceName()`: a `namespace_name`.
   *
   * ```text
   * name [\ name…]
   * ```
   */
  export interface NamespaceName {
    /** The children, in order. Each is `name` */
    children: (Child<"name"> | Leaf | string)[];
  }
  /**
   * The input of `b.namespaceUseClause()`: a `namespace_use_clause`.
   *
   * ```text
   * [‹type›] (name | qualified_name) [as ‹alias›]
   * ```
   */
  export interface NamespaceUseClause {
    /** `name` */
    alias?: Child<"name"> | Leaf | string;
    /** `const`, `function` */
    type?: "const" | "function";
    /** The children, in order. Each is one of `name`, `qualified_name` */
    children: (Child<"name" | "qualified_name"> | Leaf | string)[];
  }
  /**
   * The input of `b.namespaceUseDeclaration()`: a `namespace_use_declaration`.
   *
   * ```text
   * use (namespace_use_clause [, namespace_use_clause…] | [‹type›] namespace_name \ ‹body›) ;
   * ```
   */
  export interface NamespaceUseDeclaration {
    /** `namespace_use_group` */
    body?: Child<"namespace_use_group">;
    /** `const`, `function` */
    type?: "const" | "function";
    /** The children, in order. Each is one of `namespace_name`, `namespace_use_clause` */
    children: Child<"namespace_name" | "namespace_use_clause">[];
  }
  /**
   * The input of `b.namespaceUseGroup()`: a `namespace_use_group`.
   *
   * ```text
   * { namespace_use_clause [, namespace_use_clause…] }
   * ```
   */
  export interface NamespaceUseGroup {
    /** The children, in order. Each is `namespace_use_clause` */
    children: Child<"namespace_use_clause">[];
  }
  /**
   * The input of `b.nowdoc()`: a `nowdoc`.
   *
   * ```text
   * <<< ' ‹identifier› ' (‹value› ‹text› | [‹value›]) ‹endTag›
   * ```
   */
  export interface Nowdoc {
    /** `heredoc_end` */
    endTag: Child<"heredoc_end"> | Leaf | string;
    /** `heredoc_start` */
    identifier: Child<"heredoc_start"> | Leaf | string;
    /** `nowdoc_body` */
    value?: Child<"nowdoc_body">;
  }
  /**
   * The input of `b.nowdocBody()`: a `nowdoc_body`.
   *
   * ```text
   * ‹text›
   * ```
   */
  export interface NowdocBody {
    /** The children, in order. Each is `nowdoc_string` */
    children: (Child<"nowdoc_string"> | Leaf | string)[];
  }
  /**
   * The input of `b.nullsafeMemberAccessExpression()`: a `nullsafe_member_access_expression`.
   *
   * ```text
   * ‹object› ?-> (‹name› | { ‹name› })
   * ```
   */
  export interface NullsafeMemberAccessExpression {
    /** One of `dynamic_variable_name`, `expression`, `name`, `variable_name` */
    name:
      | Child<"dynamic_variable_name" | Kind.Expression | "name" | "variable_name">
      | Leaf
      | string;
    /** One of `array_creation_expression`, `cast_expression`, `class_constant_access_expression`, `dynamic_variable_name`, `encapsed_string`, `function_call_expression`, … */
    object:
      | Child<
          | "array_creation_expression"
          | "cast_expression"
          | "class_constant_access_expression"
          | "dynamic_variable_name"
          | "encapsed_string"
          | "function_call_expression"
          | "heredoc"
          | "member_access_expression"
          | "member_call_expression"
          | "name"
          | "nowdoc"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "qualified_name"
          | "relative_name"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "string"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.nullsafeMemberCallExpression()`: a `nullsafe_member_call_expression`.
   *
   * ```text
   * ‹object› ?-> (‹name› | { ‹name› }) ‹arguments›
   * ```
   */
  export interface NullsafeMemberCallExpression {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments">;
    /** One of `dynamic_variable_name`, `expression`, `name`, `variable_name` */
    name:
      | Child<"dynamic_variable_name" | Kind.Expression | "name" | "variable_name">
      | Leaf
      | string;
    /** One of `array_creation_expression`, `cast_expression`, `class_constant_access_expression`, `dynamic_variable_name`, `encapsed_string`, `function_call_expression`, … */
    object:
      | Child<
          | "array_creation_expression"
          | "cast_expression"
          | "class_constant_access_expression"
          | "dynamic_variable_name"
          | "encapsed_string"
          | "function_call_expression"
          | "heredoc"
          | "member_access_expression"
          | "member_call_expression"
          | "name"
          | "nowdoc"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "qualified_name"
          | "relative_name"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "string"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.objectCreationExpression()`: a `object_creation_expression`.
   *
   * ```text
   * (new (((name | qualified_name | relative_name) | ((variable_name | dynamic_variable_name) | subscript_expression | member_access_expression…
   * ```
   */
  export interface ObjectCreationExpression {
    /** The children, in order. Each is one of `anonymous_class`, `arguments`, `dynamic_variable_name`, `member_access_expression`, `name`, `nullsafe_member_access_expression`, … */
    children?: (
      | Child<
          | "anonymous_class"
          | "arguments"
          | "dynamic_variable_name"
          | "member_access_expression"
          | "name"
          | "nullsafe_member_access_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "qualified_name"
          | "relative_name"
          | "scoped_property_access_expression"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string
    )[];
    /** Prints the `new` keyword. */
    new?: boolean;
  }
  /**
   * The input of `b.optionalType()`: a `optional_type`.
   *
   * ```text
   * ? (named_type | primitive_type)
   * ```
   */
  export interface OptionalType {
    /** The children, in order. Each is one of `named_type`, `primitive_type` */
    children: (Child<"named_type" | "primitive_type"> | Leaf | string)[];
  }
  /**
   * The input of `b.pair()`: a `pair`.
   *
   * ```text
   * foreach_pair
   * ```
   */
  export interface Pair {
    /** The children, in order. Each is one of `by_ref`, `expression`, `list_literal` */
    children: (Child<"by_ref" | Kind.Expression | "list_literal"> | Leaf | string)[];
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
   * The input of `b.printIntrinsic()`: a `print_intrinsic`.
   *
   * ```text
   * print expression
   * ```
   */
  export interface PrintIntrinsic {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.program()`: a `program`.
   *
   * ```text
   * [php_tag] [statement…] [php_end_tag]
   * ```
   */
  export interface Program {
    /** The children, in order. Each is one of `php_end_tag`, `php_tag`, `statement` */
    children?: (Child<"php_end_tag" | "php_tag" | Kind.Statement> | Leaf | string)[];
  }
  /**
   * The input of `b.propertyDeclaration()`: a `property_declaration`.
   *
   * ```text
   * [‹attributes›] (var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)… [‹type›] pr…
   * ```
   */
  export interface PropertyDeclaration {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** The children, in order. Each is one of `abstract_modifier`, `final_modifier`, `property_element`, `property_hook_list`, `readonly_modifier`, `static_modifier`, … */
    children?: (
      | Child<
          | "abstract_modifier"
          | "final_modifier"
          | "property_element"
          | "property_hook_list"
          | "readonly_modifier"
          | "static_modifier"
          | "var_modifier"
          | "visibility_modifier"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.propertyElement()`: a `property_element`.
   *
   * ```text
   * ‹name› [= ‹defaultValue›]
   * ```
   */
  export interface PropertyElement {
    /** `expression` */
    defaultValue?: Child<Kind.Expression> | Leaf | string;
    /** `variable_name` */
    name: Child<"variable_name">;
  }
  /**
   * The input of `b.propertyHook()`: a `property_hook`.
   *
   * ```text
   * [‹attributes›] [‹final›] [‹referenceModifier›] name [‹parameters›] (=> ‹body› ; | ‹body› | ;)
   * ```
   */
  export interface PropertyHook {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** One of `compound_statement`, `expression`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement" | Kind.Expression> | Leaf | string;
    /** `final_modifier` */
    final?: Child<"final_modifier"> | Leaf | string;
    /** `formal_parameters`. Leave it out for an empty `formal_parameters`. */
    parameters?: Child<"formal_parameters">;
    /** `reference_modifier` */
    referenceModifier?: Child<"reference_modifier"> | Leaf | string;
    /** The children, in order. Each is `name` */
    children: (Child<"name"> | Leaf | string)[];
  }
  /**
   * The input of `b.propertyHookList()`: a `property_hook_list`.
   *
   * ```text
   * { [property_hook…] }
   * ```
   */
  export interface PropertyHookList {
    /** The children, in order. Each is `property_hook` */
    children?: Child<"property_hook">[];
  }
  /**
   * The input of `b.propertyPromotionParameter()`: a `property_promotion_parameter`.
   *
   * ```text
   * [‹attributes›] ‹visibility› [‹readonly›] [‹type›] ‹name› [= ‹defaultValue›] [property_hook_list]
   * ```
   */
  export interface PropertyPromotionParameter {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `expression` */
    defaultValue?: Child<Kind.Expression> | Leaf | string;
    /** One of `by_ref`, `variable_name` */
    name: Child<"by_ref" | "variable_name">;
    /** `readonly_modifier` */
    readonly?: Child<"readonly_modifier"> | Leaf | string;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
    /** `visibility_modifier` */
    visibility: Child<"visibility_modifier">;
    /** The children, in order. Each is `property_hook_list` */
    children?: Child<"property_hook_list">[];
  }
  /**
   * The input of `b.qualifiedName()`: a `qualified_name`.
   *
   * ```text
   * ‹prefix› name
   * ```
   */
  export interface QualifiedName {
    /** `namespace_name`, or `\` */
    prefix: Many<Child<"namespace_name"> | "\\">;
    /** The children, in order. Each is `name` */
    children: (Child<"name"> | Leaf | string)[];
  }
  /**
   * The input of `b.referenceAssignmentExpression()`: a `reference_assignment_expression`.
   *
   * ```text
   * ‹left› = & ‹right›
   * ```
   */
  export interface ReferenceAssignmentExpression {
    /** One of `cast_expression`, `dynamic_variable_name`, `function_call_expression`, `list_literal`, `member_access_expression`, `member_call_expression`, … */
    left: Child<
      | "cast_expression"
      | "dynamic_variable_name"
      | "function_call_expression"
      | "list_literal"
      | "member_access_expression"
      | "member_call_expression"
      | "nullsafe_member_access_expression"
      | "nullsafe_member_call_expression"
      | "scoped_call_expression"
      | "scoped_property_access_expression"
      | "subscript_expression"
      | "variable_name"
    >;
    /** `expression` */
    right: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.relativeName()`: a `relative_name`.
   *
   * ```text
   * ‹prefix› name
   * ```
   */
  export interface RelativeName {
    /** `namespace_name`, or `\`, `namespace` */
    prefix: Many<Child<"namespace_name"> | "\\" | "namespace">;
    /** The children, in order. Each is `name` */
    children: (Child<"name"> | Leaf | string)[];
  }
  /**
   * The input of `b.requireExpression()`: a `require_expression`.
   *
   * ```text
   * require expression
   * ```
   */
  export interface RequireExpression {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.requireOnceExpression()`: a `require_once_expression`.
   *
   * ```text
   * require_once expression
   * ```
   */
  export interface RequireOnceExpression {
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
   * The input of `b.scopedCallExpression()`: a `scoped_call_expression`.
   *
   * ```text
   * ‹scope› :: (‹name› | { ‹name› }) ‹arguments›
   * ```
   */
  export interface ScopedCallExpression {
    /** `arguments`. Leave it out for an empty `arguments`. */
    arguments?: Child<"arguments">;
    /** One of `dynamic_variable_name`, `expression`, `name`, `variable_name` */
    name:
      | Child<"dynamic_variable_name" | Kind.Expression | "name" | "variable_name">
      | Leaf
      | string;
    /** One of `array_creation_expression`, `cast_expression`, `class_constant_access_expression`, `dynamic_variable_name`, `encapsed_string`, `function_call_expression`, … */
    scope:
      | Child<
          | "array_creation_expression"
          | "cast_expression"
          | "class_constant_access_expression"
          | "dynamic_variable_name"
          | "encapsed_string"
          | "function_call_expression"
          | "heredoc"
          | "member_access_expression"
          | "member_call_expression"
          | "name"
          | "nowdoc"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "qualified_name"
          | "relative_name"
          | "relative_scope"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "string"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.scopedPropertyAccessExpression()`: a `scoped_property_access_expression`.
   *
   * ```text
   * ‹scope› :: ‹name›
   * ```
   */
  export interface ScopedPropertyAccessExpression {
    /** One of `dynamic_variable_name`, `variable_name` */
    name: Child<"dynamic_variable_name" | "variable_name">;
    /** One of `array_creation_expression`, `cast_expression`, `class_constant_access_expression`, `dynamic_variable_name`, `encapsed_string`, `function_call_expression`, … */
    scope:
      | Child<
          | "array_creation_expression"
          | "cast_expression"
          | "class_constant_access_expression"
          | "dynamic_variable_name"
          | "encapsed_string"
          | "function_call_expression"
          | "heredoc"
          | "member_access_expression"
          | "member_call_expression"
          | "name"
          | "nowdoc"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | Kind.Expression
          | "qualified_name"
          | "relative_name"
          | "relative_scope"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "string"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string;
  }
  /**
   * The input of `b.sequenceExpression()`: a `sequence_expression`.
   *
   * ```text
   * expression , (sequence_expression | expression)
   * ```
   */
  export interface SequenceExpression {
    /** The children, in order. Each is one of `expression`, `sequence_expression` */
    children: (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[];
  }
  /**
   * The input of `b.shellCommandExpression()`: a `shell_command_expression`.
   *
   * ```text
   * ` [(escape_sequence | variable_name string_content | string_content | (member_access_expression | (variable_name | dynamic_variable_name) |…
   * ```
   */
  export interface ShellCommandExpression {
    /** The children, in order. Each is one of `dynamic_variable_name`, `escape_sequence`, `expression`, `member_access_expression`, `string_content`, `subscript_expression`, … */
    children?: (
      | Child<
          | "dynamic_variable_name"
          | "escape_sequence"
          | Kind.Expression
          | "member_access_expression"
          | "string_content"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.simpleParameter()`: a `simple_parameter`.
   *
   * ```text
   * [‹attributes›] [‹type›] [‹referenceModifier›] ‹name› [= ‹defaultValue›]
   * ```
   */
  export interface SimpleParameter {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `expression` */
    defaultValue?: Child<Kind.Expression> | Leaf | string;
    /** `variable_name` */
    name: Child<"variable_name">;
    /** `reference_modifier` */
    referenceModifier?: Child<"reference_modifier"> | Leaf | string;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.staticVariableDeclaration()`: a `static_variable_declaration`.
   *
   * ```text
   * ‹name› [= ‹value›]
   * ```
   */
  export interface StaticVariableDeclaration {
    /** `variable_name` */
    name: Child<"variable_name">;
    /** `expression` */
    value?: Child<Kind.Expression> | Leaf | string;
  }
  /**
   * The input of `b.string()`: a `string`.
   *
   * ```text
   * (‹text› | ') [(escape_sequence | string_content)…] '
   * ```
   */
  export interface String {
    /** The children, in order. Each is one of `escape_sequence`, `string_content` */
    children?: (Child<"escape_sequence" | "string_content"> | Leaf | string)[];
  }
  /**
   * The input of `b.subscriptExpression()`: a `subscript_expression`.
   *
   * ```text
   * variable_name [ (integer | unary_op_expression | name | variable_name) ]
   * ```
   */
  export interface SubscriptExpression {
    /** The children, in order. Each is one of `array_creation_expression`, `class_constant_access_expression`, `dynamic_variable_name`, `encapsed_string`, `expression`, `function_call_expression`, … */
    children: (
      | Child<
          | "array_creation_expression"
          | "class_constant_access_expression"
          | "dynamic_variable_name"
          | "encapsed_string"
          | Kind.Expression
          | "function_call_expression"
          | "heredoc"
          | "integer"
          | "member_access_expression"
          | "member_call_expression"
          | "name"
          | "nowdoc"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "object_creation_expression"
          | "parenthesized_expression"
          | "qualified_name"
          | "relative_name"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "string"
          | "subscript_expression"
          | "variable_name"
        >
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.switchBlock()`: a `switch_block`.
   *
   * ```text
   * ({ [(case_statement | default_statement)…] } | : [(case_statement | default_statement)…] endswitch ;)
   * ```
   */
  export interface SwitchBlock {
    /** The children, in order. Each is one of `case_statement`, `default_statement` */
    children?: Child<"case_statement" | "default_statement">[];
    /** Prints the `endswitch` keyword. */
    endswitch?: boolean;
  }
  /**
   * The input of `b.switchStatement()`: a `switch_statement`.
   *
   * ```text
   * switch ‹condition› ‹body›
   * ```
   */
  export interface SwitchStatement {
    /** `switch_block` */
    body: Child<"switch_block">;
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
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
   * The input of `b.traitDeclaration()`: a `trait_declaration`.
   *
   * ```text
   * [‹attributes›] trait ‹name› ‹body›
   * ```
   */
  export interface TraitDeclaration {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `declaration_list`. Leave it out for an empty `declaration_list`. */
    body?: Child<"declaration_list">;
    /** `name` */
    name: Child<"name"> | Leaf | string;
  }
  /**
   * The input of `b.tryStatement()`: a `try_statement`.
   *
   * ```text
   * try ‹body› (catch_clause | finally_clause)…
   * ```
   */
  export interface TryStatement {
    /** `compound_statement`. Leave it out for an empty `compound_statement`. */
    body?: Child<"compound_statement">;
    /** The children, in order. Each is one of `catch_clause`, `finally_clause` */
    children: Child<"catch_clause" | "finally_clause">[];
  }
  /**
   * The input of `b.typeList()`: a `type_list`.
   *
   * ```text
   * named_type [| named_type…]
   * ```
   */
  export interface TypeList {
    /** The children, in order. Each is `named_type` */
    children: Child<"named_type">[];
  }
  /**
   * The input of `b.unaryOpExpression()`: a `unary_op_expression`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   */
  export interface UnaryOpExpression {
    /** `expression` */
    argument?: Child<Kind.Expression> | Leaf | string;
    /** `!`, `+`, `-`, `~` */
    operator?: "!" | "+" | "-" | "~";
    /** The children, in order. Each is `integer` */
    children?: (Child<"integer"> | Leaf | string)[];
  }
  /**
   * The input of `b.unionType()`: a `union_type`.
   *
   * ```text
   * (optional_type | named_type | primitive_type) [| (optional_type | named_type | primitive_type)…]
   * ```
   */
  export interface UnionType {
    /** The children, in order. Each is one of `named_type`, `optional_type`, `primitive_type` */
    children: (Child<"named_type" | "optional_type" | "primitive_type"> | Leaf | string)[];
  }
  /**
   * The input of `b.unsetStatement()`: a `unset_statement`.
   *
   * ```text
   * unset ( (cast_expression | ((variable_name | dynamic_variable_name) | subscript_expression | member_access_expression | nullsafe_member_acc…
   * ```
   */
  export interface UnsetStatement {
    /** The children, in order. Each is one of `cast_expression`, `dynamic_variable_name`, `function_call_expression`, `member_access_expression`, `member_call_expression`, `nullsafe_member_access_expression`, … */
    children: Child<
      | "cast_expression"
      | "dynamic_variable_name"
      | "function_call_expression"
      | "member_access_expression"
      | "member_call_expression"
      | "nullsafe_member_access_expression"
      | "nullsafe_member_call_expression"
      | "scoped_call_expression"
      | "scoped_property_access_expression"
      | "subscript_expression"
      | "variable_name"
    >[];
  }
  /**
   * The input of `b.updateExpression()`: a `update_expression`.
   *
   * ```text
   * (‹operator› ‹argument› | ‹argument› ‹operator›)
   * ```
   */
  export interface UpdateExpression {
    /** One of `cast_expression`, `dynamic_variable_name`, `function_call_expression`, `member_access_expression`, `member_call_expression`, `nullsafe_member_access_expression`, … */
    argument: Child<
      | "cast_expression"
      | "dynamic_variable_name"
      | "function_call_expression"
      | "member_access_expression"
      | "member_call_expression"
      | "nullsafe_member_access_expression"
      | "nullsafe_member_call_expression"
      | "scoped_call_expression"
      | "scoped_property_access_expression"
      | "subscript_expression"
      | "variable_name"
    >;
    /** `++`, `--` */
    operator: "++" | "--";
  }
  /**
   * The input of `b.useAsClause()`: a `use_as_clause`.
   *
   * ```text
   * (class_constant_access_expression | name) as ([visibility_modifier] name | visibility_modifier [name])
   * ```
   */
  export interface UseAsClause {
    /** The children, in order. Each is one of `class_constant_access_expression`, `name`, `visibility_modifier` */
    children: (
      | Child<"class_constant_access_expression" | "name" | "visibility_modifier">
      | Leaf
      | string
    )[];
  }
  /**
   * The input of `b.useDeclaration()`: a `use_declaration`.
   *
   * ```text
   * use (name | qualified_name | relative_name) [, (name | qualified_name | relative_name)…] (use_list | ;)
   * ```
   */
  export interface UseDeclaration {
    /** The children, in order. Each is one of `name`, `qualified_name`, `relative_name`, `use_list` */
    children?: (Child<"name" | "qualified_name" | "relative_name" | "use_list"> | Leaf | string)[];
  }
  /**
   * The input of `b.useInsteadOfClause()`: a `use_instead_of_clause`.
   *
   * ```text
   * class_constant_access_expression insteadof name
   * ```
   */
  export interface UseInsteadOfClause {
    /** The children, in order. Each is one of `class_constant_access_expression`, `name` */
    children: (Child<"class_constant_access_expression" | "name"> | Leaf | string)[];
  }
  /**
   * The input of `b.useList()`: a `use_list`.
   *
   * ```text
   * { [(use_instead_of_clause | use_as_clause) ;…] }
   * ```
   */
  export interface UseList {
    /** The children, in order. Each is one of `use_as_clause`, `use_instead_of_clause` */
    children?: Child<"use_as_clause" | "use_instead_of_clause">[];
  }
  /**
   * The input of `b.variableName()`: a `variable_name`.
   *
   * ```text
   * $ name
   * ```
   */
  export interface VariableName {
    /** The children, in order. Each is `name` */
    children: (Child<"name"> | Leaf | string)[];
  }
  /**
   * The input of `b.variadicParameter()`: a `variadic_parameter`.
   *
   * ```text
   * [‹attributes›] [‹type›] [‹referenceModifier›] ... ‹name›
   * ```
   */
  export interface VariadicParameter {
    /** `attribute_list` */
    attributes?: Child<"attribute_list">;
    /** `variable_name` */
    name: Child<"variable_name">;
    /** `reference_modifier` */
    referenceModifier?: Child<"reference_modifier"> | Leaf | string;
    /** `type` */
    type?: Child<Kind.Type> | Leaf | string;
  }
  /**
   * The input of `b.variadicUnpacking()`: a `variadic_unpacking`.
   *
   * ```text
   * ... expression
   * ```
   */
  export interface VariadicUnpacking {
    /** The children, in order. Each is `expression` */
    children: (Child<Kind.Expression> | Leaf | string)[];
  }
  /**
   * The input of `b.visibilityModifier()`: a `visibility_modifier`.
   *
   * ```text
   * (public | protected | private) [ operation ]
   * ```
   */
  export interface VisibilityModifier {
    /** The children, in order. Each is `operation` */
    children?: (Child<"operation"> | Leaf | string)[];
    /** Prints the `private` keyword. */
    private?: boolean;
    /** Prints the `protected` keyword. */
    protected?: boolean;
    /** Prints the `public` keyword. */
    public?: boolean;
  }
  /**
   * The input of `b.whileStatement()`: a `while_statement`.
   *
   * ```text
   * while ‹condition› (‹body› | ‹body› endwhile ;)
   * ```
   */
  export interface WhileStatement {
    /** One of `colon_block`, `statement` */
    body: Child<"colon_block" | Kind.Statement> | Leaf | string;
    /** One of `parenthesized_expression`, `expression` */
    condition: Child<"parenthesized_expression" | Kind.Expression> | Leaf | string;
    /** Prints the `endwhile` keyword. */
    endwhile?: boolean;
  }
  /**
   * The input of `b.yieldExpression()`: a `yield_expression`.
   *
   * ```text
   * (yield [array_element_initializer] | yield from expression)
   * ```
   */
  export interface YieldExpression {
    /** The children, in order. Each is one of `array_element_initializer`, `expression` */
    children?: (Child<"array_element_initializer" | Kind.Expression> | Leaf | string)[];
    /** Prints the `yield` keyword. */
    yield?: boolean;
  }
}

/** `root.builder`: a builder for each node kind. */
export interface Builders extends BuilderExtras {
  /**
   * A `abstract_modifier`, from its text.
   *
   * ```text
   * abstract
   * ```
   */
  abstractModifier(text?: string): Built<"abstract_modifier">;
  /**
   * Builds a `anonymous_class`.
   *
   * ```text
   * [‹attributes›] [(var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)…] class [ar…
   * ```
   *
   * Optional: `attributes`, `body`, `children`.
   */
  anonymousClass(
    input?:
      | Input.AnonymousClass
      | (
          | Child<
              | "abstract_modifier"
              | "arguments"
              | "base_clause"
              | "class_interface_clause"
              | "final_modifier"
              | "readonly_modifier"
              | "static_modifier"
              | "var_modifier"
              | "visibility_modifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"anonymous_class">;
  /**
   * Builds a `anonymous_function`.
   *
   * ```text
   * [‹attributes›] [‹staticModifier›] function [‹referenceModifier›] ‹parameters› [anonymous_function_use_clause] [: ‹returnType›] ‹body›
   * ```
   *
   * Optional: `attributes`, `body`, `parameters`, `referenceModifier`, `returnType`, `staticModifier`, `children`.
   */
  anonymousFunction(
    input?: Input.AnonymousFunction | Child<"anonymous_function_use_clause">[],
  ): Built<"anonymous_function">;
  /**
   * Builds a `anonymous_function_use_clause`.
   *
   * ```text
   * use ( (by_ref | variable_name) [, (by_ref | variable_name)…] [,] )
   * ```
   *
   * Required: `children`.
   */
  anonymousFunctionUseClause(
    input: Input.AnonymousFunctionUseClause | Child<"by_ref" | "variable_name">[],
  ): Built<"anonymous_function_use_clause">;
  /**
   * Builds a `argument`.
   *
   * ```text
   * [‹name› :] [‹referenceModifier›] (name | variadic_unpacking | expression)
   * ```
   *
   * Required: `children`.
   * Optional: `name`, `referenceModifier`.
   */
  argument(
    input:
      | Input.Argument
      | (Child<Kind.Expression | "name" | "variadic_unpacking"> | Leaf | string)[],
  ): Built<"argument">;
  /**
   * Builds a `arguments`.
   *
   * ```text
   * ( [argument [, argument…] [,] | variadic_placeholder] )
   * ```
   *
   * Optional: `children`.
   */
  arguments(
    input?: Input.Arguments | (Child<"argument" | "variadic_placeholder"> | Leaf | string)[],
  ): Built<"arguments">;
  /**
   * Builds a `array_creation_expression`.
   *
   * ```text
   * (array ( [array_element_initializer [, array_element_initializer…]] [,] ) | [ [array_element_initializer [, array_element_initializer…]] [,…
   * ```
   *
   * Optional: `children`.
   * Keywords: `array`.
   */
  arrayCreationExpression(
    input?: Input.ArrayCreationExpression | Child<"array_element_initializer">[],
  ): Built<"array_creation_expression">;
  /**
   * Builds a `array_element_initializer`.
   *
   * ```text
   * ((by_ref | expression) | expression => (by_ref | expression) | variadic_unpacking)
   * ```
   *
   * Required: `children`.
   */
  arrayElementInitializer(
    input:
      | Input.ArrayElementInitializer
      | (Child<"by_ref" | Kind.Expression | "variadic_unpacking"> | Leaf | string)[],
  ): Built<"array_element_initializer">;
  /**
   * Builds a `arrow_function`.
   *
   * ```text
   * [‹attributes›] [‹staticModifier›] fn [‹referenceModifier›] ‹parameters› [: ‹returnType›] => ‹body›
   * ```
   *
   * Required: `body`.
   * Optional: `attributes`, `parameters`, `referenceModifier`, `returnType`, `staticModifier`.
   */
  arrowFunction(input: Input.ArrowFunction): Built<"arrow_function">;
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
   * Builds a `attribute`.
   *
   * ```text
   * (name | qualified_name | relative_name) [‹parameters›]
   * ```
   *
   * Required: `children`.
   * Optional: `parameters`.
   */
  attribute(
    input: Input.Attribute | (Child<"name" | "qualified_name" | "relative_name"> | Leaf | string)[],
  ): Built<"attribute">;
  /**
   * Builds a `attribute_group`.
   *
   * ```text
   * #[ attribute [, attribute…] [,] ]
   * ```
   *
   * Required: `children`.
   */
  attributeGroup(input: Input.AttributeGroup | Child<"attribute">[]): Built<"attribute_group">;
  /**
   * Builds a `attribute_list`.
   *
   * ```text
   * attribute_group…
   * ```
   *
   * Required: `children`.
   */
  attributeList(input: Input.AttributeList | Child<"attribute_group">[]): Built<"attribute_list">;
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
   * Builds a `base_clause`.
   *
   * ```text
   * extends (name | qualified_name | relative_name) [, (name | qualified_name | relative_name)…]
   * ```
   *
   * Required: `children`.
   */
  baseClause(
    input:
      | Input.BaseClause
      | (Child<"name" | "qualified_name" | "relative_name"> | Leaf | string)[],
  ): Built<"base_clause">;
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
   * A `boolean`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  boolean(text?: string): Built<"boolean">;
  /**
   * Builds a `break_statement`.
   *
   * ```text
   * break [expression] ;
   * ```
   *
   * Optional: `children`.
   */
  breakStatement(
    input?: Input.BreakStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"break_statement">;
  /**
   * Builds a `by_ref`.
   *
   * ```text
   * & (cast_expression | ((variable_name | dynamic_variable_name) | subscript_expression | member_access_expression | nullsafe_member_access_ex…
   * ```
   *
   * Required: `children`.
   */
  byRef(
    input:
      | Input.ByRef
      | Child<
          | "cast_expression"
          | "dynamic_variable_name"
          | "function_call_expression"
          | "member_access_expression"
          | "member_call_expression"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "subscript_expression"
          | "variable_name"
        >[],
  ): Built<"by_ref">;
  /**
   * Builds a `case_statement`.
   *
   * ```text
   * case ‹value› (: | ;) [statement…]
   * ```
   *
   * Required: `value`.
   * Optional: `children`.
   */
  caseStatement(input: Input.CaseStatement): Built<"case_statement">;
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
   * A `cast_type`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  castType(text?: string): Built<"cast_type">;
  /**
   * Builds a `catch_clause`.
   *
   * ```text
   * catch ( ‹type› [‹name›] ) ‹body›
   * ```
   *
   * Required: `type`.
   * Optional: `body`, `name`.
   */
  catchClause(input: Input.CatchClause): Built<"catch_clause">;
  /**
   * Builds a `class_constant_access_expression`.
   *
   * ```text
   * (relative_scope | (name | qualified_name | relative_name) | ((cast_expression | (subscript_expression | member_access_expression | nullsafe…
   * ```
   *
   * Required: `children`.
   */
  classConstantAccessExpression(
    input:
      | Input.ClassConstantAccessExpression
      | (
          | Child<
              | "array_creation_expression"
              | "cast_expression"
              | "class_constant_access_expression"
              | "dynamic_variable_name"
              | "encapsed_string"
              | "function_call_expression"
              | "heredoc"
              | "member_access_expression"
              | "member_call_expression"
              | "name"
              | "nowdoc"
              | "nullsafe_member_access_expression"
              | "nullsafe_member_call_expression"
              | "object_creation_expression"
              | "parenthesized_expression"
              | Kind.Expression
              | "qualified_name"
              | "relative_name"
              | "relative_scope"
              | "scoped_call_expression"
              | "scoped_property_access_expression"
              | "string"
              | "subscript_expression"
              | "variable_name"
            >
          | Leaf
          | string
        )[],
  ): Built<"class_constant_access_expression">;
  /**
   * Builds a `class_declaration`.
   *
   * ```text
   * [‹attributes›] [(var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)…] class ‹na…
   * ```
   *
   * Required: `name`.
   * Optional: `attributes`, `body`, `children`.
   */
  classDeclaration(input: Input.ClassDeclaration): Built<"class_declaration">;
  /**
   * Builds a `class_interface_clause`.
   *
   * ```text
   * implements (name | qualified_name | relative_name) [, (name | qualified_name | relative_name)…]
   * ```
   *
   * Required: `children`.
   */
  classInterfaceClause(
    input:
      | Input.ClassInterfaceClause
      | (Child<"name" | "qualified_name" | "relative_name"> | Leaf | string)[],
  ): Built<"class_interface_clause">;
  /**
   * Builds a `clone_expression`.
   *
   * ```text
   * clone primary_expression
   * ```
   *
   * Required: `children`.
   */
  cloneExpression(
    input: Input.CloneExpression | (Child<Kind.PrimaryExpression> | Leaf | string)[],
  ): Built<"clone_expression">;
  /**
   * Builds a `colon_block`.
   *
   * ```text
   * : [statement…]
   * ```
   *
   * Optional: `children`.
   */
  colonBlock(
    input?: Input.ColonBlock | (Child<Kind.Statement> | Leaf | string)[],
  ): Built<"colon_block">;
  /**
   * Builds a `compound_statement`.
   *
   * ```text
   * { [statement…] }
   * ```
   *
   * Optional: `children`.
   */
  compoundStatement(
    input?: Input.CompoundStatement | (Child<Kind.Statement> | Leaf | string)[],
  ): Built<"compound_statement">;
  /**
   * Builds a `conditional_expression`.
   *
   * ```text
   * ‹condition› ? [‹body›] : ‹alternative›
   * ```
   *
   * Required: `alternative`, `condition`.
   * Optional: `body`.
   */
  conditionalExpression(input: Input.ConditionalExpression): Built<"conditional_expression">;
  /**
   * Builds a `const_declaration`.
   *
   * ```text
   * [‹attributes›] [(var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)…] const [‹t…
   * ```
   *
   * Required: `children`.
   * Optional: `attributes`, `type`.
   */
  constDeclaration(
    input:
      | Input.ConstDeclaration
      | (
          | Child<
              | "abstract_modifier"
              | "const_element"
              | "final_modifier"
              | "readonly_modifier"
              | "static_modifier"
              | "var_modifier"
              | "visibility_modifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"const_declaration">;
  /**
   * Builds a `const_element`.
   *
   * ```text
   * name = expression
   * ```
   *
   * Required: `children`.
   */
  constElement(
    input: Input.ConstElement | (Child<Kind.Expression | "name"> | Leaf | string)[],
  ): Built<"const_element">;
  /**
   * Builds a `continue_statement`.
   *
   * ```text
   * continue [expression] ;
   * ```
   *
   * Optional: `children`.
   */
  continueStatement(
    input?: Input.ContinueStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"continue_statement">;
  /**
   * Builds a `declaration_list`.
   *
   * ```text
   * { [(const_declaration | property_declaration | method_declaration | use_declaration)…] }
   * ```
   *
   * Optional: `children`.
   */
  declarationList(
    input?:
      | Input.DeclarationList
      | Child<
          "const_declaration" | "method_declaration" | "property_declaration" | "use_declaration"
        >[],
  ): Built<"declaration_list">;
  /**
   * Builds a `declare_directive`.
   *
   * ```text
   * (ticks | encoding | strict_types) = literal
   * ```
   *
   * Required: `children`.
   * Keywords: `encoding`, `strict_types`, `ticks`.
   */
  declareDirective(
    input: Input.DeclareDirective | (Child<Kind.Literal> | Leaf | string)[],
  ): Built<"declare_directive">;
  /**
   * Builds a `declare_statement`.
   *
   * ```text
   * declare ( declare_directive ) (statement | ; | : [statement…] enddeclare ;)
   * ```
   *
   * Required: `children`.
   * Keywords: `enddeclare`.
   */
  declareStatement(
    input: Input.DeclareStatement | (Child<"declare_directive" | Kind.Statement> | Leaf | string)[],
  ): Built<"declare_statement">;
  /**
   * Builds a `default_statement`.
   *
   * ```text
   * default (: | ;) [statement…]
   * ```
   *
   * Optional: `children`.
   */
  defaultStatement(
    input?: Input.DefaultStatement | (Child<Kind.Statement> | Leaf | string)[],
  ): Built<"default_statement">;
  /**
   * Builds a `disjunctive_normal_form_type`.
   *
   * ```text
   * (( intersection_type ) | (optional_type | named_type | primitive_type)) [| (( intersection_type ) | (optional_type | named_type | primitive…
   * ```
   *
   * Required: `children`.
   */
  disjunctiveNormalFormType(
    input:
      | Input.DisjunctiveNormalFormType
      | (
          | Child<"intersection_type" | "named_type" | "optional_type" | "primitive_type">
          | Leaf
          | string
        )[],
  ): Built<"disjunctive_normal_form_type">;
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
   * Builds a `dynamic_variable_name`.
   *
   * ```text
   * ($ (variable_name | dynamic_variable_name) | $ { expression })
   * ```
   *
   * Required: `children`.
   */
  dynamicVariableName(
    input:
      | Input.DynamicVariableName
      | (Child<"dynamic_variable_name" | Kind.Expression | "variable_name"> | Leaf | string)[],
  ): Built<"dynamic_variable_name">;
  /**
   * Builds a `echo_statement`.
   *
   * ```text
   * echo (expression | sequence_expression) ;
   * ```
   *
   * Required: `children`.
   */
  echoStatement(
    input: Input.EchoStatement | (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[],
  ): Built<"echo_statement">;
  /**
   * Builds a `else_clause`.
   *
   * ```text
   * else ‹body›
   * ```
   *
   * Required: `body`.
   */
  elseClause(input: Input.ElseClause): Built<"else_clause">;
  /**
   * Builds a `else_if_clause`.
   *
   * ```text
   * elseif ‹condition› ‹body›
   * ```
   *
   * Required: `body`, `condition`.
   */
  elseIfClause(input: Input.ElseIfClause): Built<"else_if_clause">;
  /**
   * A `empty_statement`, from its text.
   *
   * ```text
   * ;
   * ```
   */
  emptyStatement(text?: string): Built<"empty_statement">;
  /**
   * Builds a `encapsed_string`.
   *
   * ```text
   * (‹text› | ") [(escape_sequence | variable_name string_content | string_content | (member_access_expression | (variable_name | dynamic_varia…
   * ```
   *
   * Optional: `children`.
   */
  encapsedString(
    input?:
      | Input.EncapsedString
      | (
          | Child<
              | "dynamic_variable_name"
              | "escape_sequence"
              | Kind.Expression
              | "member_access_expression"
              | "string_content"
              | "subscript_expression"
              | "variable_name"
            >
          | Leaf
          | string
        )[],
  ): Built<"encapsed_string">;
  /**
   * Builds a `enum_case`.
   *
   * ```text
   * [‹attributes›] case ‹name› [= ‹value›] ;
   * ```
   *
   * Required: `name`.
   * Optional: `attributes`, `value`.
   */
  enumCase(input: Input.EnumCase): Built<"enum_case">;
  /**
   * Builds a `enum_declaration`.
   *
   * ```text
   * [‹attributes›] enum ‹name› [: primitive_type] [class_interface_clause] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `attributes`, `body`, `children`.
   */
  enumDeclaration(input: Input.EnumDeclaration): Built<"enum_declaration">;
  /**
   * Builds a `enum_declaration_list`.
   *
   * ```text
   * { [(const_declaration | enum_case | method_declaration | use_declaration)…] }
   * ```
   *
   * Optional: `children`.
   */
  enumDeclarationList(
    input?:
      | Input.EnumDeclarationList
      | Child<"const_declaration" | "enum_case" | "method_declaration" | "use_declaration">[],
  ): Built<"enum_declaration_list">;
  /**
   * Builds a `error_suppression_expression`.
   *
   * ```text
   * @ expression
   * ```
   *
   * Required: `children`.
   */
  errorSuppressionExpression(
    input: Input.ErrorSuppressionExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"error_suppression_expression">;
  /**
   * Builds a `exit_statement`.
   *
   * ```text
   * exit [ [expression] ] ;
   * ```
   *
   * Optional: `children`.
   */
  exitStatement(
    input?: Input.ExitStatement | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"exit_statement">;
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
   * A `final_modifier`, from its text.
   *
   * ```text
   * final
   * ```
   */
  finalModifier(text?: string): Built<"final_modifier">;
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
   * Builds a `for_statement`.
   *
   * ```text
   * for ( [‹initialize›] ; [‹condition›] ; [‹update›] ) (; | ‹body› | : ‹body› endfor ;)
   * ```
   *
   * Optional: `body`, `condition`, `initialize`, `update`.
   * Keywords: `endfor`.
   */
  forStatement(input?: Input.ForStatement): Built<"for_statement">;
  /**
   * Builds a `foreach_statement`.
   *
   * ```text
   * foreach ( expression as (pair | (by_ref | expression | list_literal)) ) (; | ‹body› | ‹body› endforeach ;)
   * ```
   *
   * Required: `children`.
   * Optional: `body`.
   * Keywords: `endforeach`.
   */
  foreachStatement(
    input:
      | Input.ForeachStatement
      | (Child<"by_ref" | Kind.Expression | "list_literal" | "pair"> | Leaf | string)[],
  ): Built<"foreach_statement">;
  /**
   * Builds a `formal_parameters`.
   *
   * ```text
   * ( [(simple_parameter | variadic_parameter | property_promotion_parameter) [, (simple_parameter | variadic_parameter | property_promotion_pa…
   * ```
   *
   * Optional: `children`.
   */
  formalParameters(
    input?:
      | Input.FormalParameters
      | Child<"property_promotion_parameter" | "simple_parameter" | "variadic_parameter">[],
  ): Built<"formal_parameters">;
  /**
   * Builds a `function_call_expression`.
   *
   * ```text
   * ‹function› ‹arguments›
   * ```
   *
   * Required: `function`.
   * Optional: `arguments`.
   */
  functionCallExpression(input: Input.FunctionCallExpression): Built<"function_call_expression">;
  /**
   * Builds a `function_definition`.
   *
   * ```text
   * [‹attributes›] function [reference_modifier] ‹name› ‹parameters› [: ‹returnType›] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `attributes`, `body`, `parameters`, `returnType`, `children`.
   */
  functionDefinition(input: Input.FunctionDefinition): Built<"function_definition">;
  /**
   * Builds a `function_static_declaration`.
   *
   * ```text
   * static static_variable_declaration [, static_variable_declaration…] ;
   * ```
   *
   * Required: `children`.
   */
  functionStaticDeclaration(
    input: Input.FunctionStaticDeclaration | Child<"static_variable_declaration">[],
  ): Built<"function_static_declaration">;
  /**
   * Builds a `global_declaration`.
   *
   * ```text
   * global (variable_name | dynamic_variable_name) [, (variable_name | dynamic_variable_name)…] ;
   * ```
   *
   * Required: `children`.
   */
  globalDeclaration(
    input: Input.GlobalDeclaration | Child<"dynamic_variable_name" | "variable_name">[],
  ): Built<"global_declaration">;
  /**
   * Builds a `goto_statement`.
   *
   * ```text
   * goto name ;
   * ```
   *
   * Required: `children`.
   */
  gotoStatement(
    input: Input.GotoStatement | (Child<"name"> | Leaf | string)[],
  ): Built<"goto_statement">;
  /**
   * Builds a `heredoc`.
   *
   * ```text
   * <<< ["] ‹identifier› ["] (‹value› ‹text› | [‹value›]) ‹endTag›
   * ```
   *
   * Required: `endTag`, `identifier`.
   * Optional: `value`.
   */
  heredoc(input: Input.Heredoc): Built<"heredoc">;
  /**
   * Builds a `heredoc_body`.
   *
   * ```text
   * ‹text› [‹text›] (escape_sequence | variable_name string_content | string_content | (member_access_expression | (variable_name | dynamic_var…
   * ```
   *
   * Required: `children`.
   */
  heredocBody(
    input:
      | Input.HeredocBody
      | (
          | Child<
              | "dynamic_variable_name"
              | "escape_sequence"
              | Kind.Expression
              | "member_access_expression"
              | "string_content"
              | "subscript_expression"
              | "variable_name"
            >
          | Leaf
          | string
        )[],
  ): Built<"heredoc_body">;
  /**
   * Builds a `if_statement`.
   *
   * ```text
   * if ‹condition› (‹body› [‹alternative›…] [‹alternative›] | ‹body› [‹alternative›…] [‹alternative›] endif ;)
   * ```
   *
   * Required: `body`, `condition`.
   * Optional: `alternative`.
   * Keywords: `endif`.
   */
  ifStatement(input: Input.IfStatement): Built<"if_statement">;
  /**
   * Builds a `include_expression`.
   *
   * ```text
   * include expression
   * ```
   *
   * Required: `children`.
   */
  includeExpression(
    input: Input.IncludeExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"include_expression">;
  /**
   * Builds a `include_once_expression`.
   *
   * ```text
   * include_once expression
   * ```
   *
   * Required: `children`.
   */
  includeOnceExpression(
    input: Input.IncludeOnceExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"include_once_expression">;
  /**
   * Builds a `interface_declaration`.
   *
   * ```text
   * [‹attributes›] interface ‹name› [base_clause] ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `attributes`, `body`, `children`.
   */
  interfaceDeclaration(input: Input.InterfaceDeclaration): Built<"interface_declaration">;
  /**
   * Builds a `intersection_type`.
   *
   * ```text
   * (optional_type | named_type | primitive_type) [& (optional_type | named_type | primitive_type)…]
   * ```
   *
   * Required: `children`.
   */
  intersectionType(
    input:
      | Input.IntersectionType
      | (Child<"named_type" | "optional_type" | "primitive_type"> | Leaf | string)[],
  ): Built<"intersection_type">;
  /**
   * Builds a `list_literal`.
   *
   * ```text
   * (list ( [list_literal | (cast_expression | ((variable_name | dynamic_variable_name) | subscript_expression | member_access_expression | nul…
   * ```
   *
   * Optional: `children`.
   * Keywords: `list`.
   */
  listLiteral(
    input?:
      | Input.ListLiteral
      | (
          | Child<
              | "by_ref"
              | "dynamic_variable_name"
              | Kind.Expression
              | "function_call_expression"
              | "list_literal"
              | "member_access_expression"
              | "member_call_expression"
              | "nullsafe_member_access_expression"
              | "nullsafe_member_call_expression"
              | "scoped_call_expression"
              | "scoped_property_access_expression"
              | "subscript_expression"
              | "variable_name"
            >
          | Leaf
          | string
        )[],
  ): Built<"list_literal">;
  /**
   * Builds a `match_block`.
   *
   * ```text
   * { [(match_conditional_expression | match_default_expression) [, (match_conditional_expression | match_default_expression)…]] [,] }
   * ```
   *
   * Optional: `children`.
   */
  matchBlock(
    input?: Input.MatchBlock | Child<"match_conditional_expression" | "match_default_expression">[],
  ): Built<"match_block">;
  /**
   * Builds a `match_condition_list`.
   *
   * ```text
   * expression [, expression…] [,]
   * ```
   *
   * Required: `children`.
   */
  matchConditionList(
    input: Input.MatchConditionList | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"match_condition_list">;
  /**
   * Builds a `match_conditional_expression`.
   *
   * ```text
   * ‹conditionalExpressions› => ‹returnExpression›
   * ```
   *
   * Required: `conditionalExpressions`, `returnExpression`.
   */
  matchConditionalExpression(
    input: Input.MatchConditionalExpression,
  ): Built<"match_conditional_expression">;
  /**
   * Builds a `match_default_expression`.
   *
   * ```text
   * default => ‹returnExpression›
   * ```
   *
   * Required: `returnExpression`.
   */
  matchDefaultExpression(input: Input.MatchDefaultExpression): Built<"match_default_expression">;
  /**
   * Builds a `match_expression`.
   *
   * ```text
   * match ‹condition› ‹body›
   * ```
   *
   * Required: `condition`.
   * Optional: `body`.
   */
  matchExpression(input: Input.MatchExpression): Built<"match_expression">;
  /**
   * Builds a `member_access_expression`.
   *
   * ```text
   * ‹object› -> (‹name› | { ‹name› })
   * ```
   *
   * Required: `name`, `object`.
   */
  memberAccessExpression(input: Input.MemberAccessExpression): Built<"member_access_expression">;
  /**
   * Builds a `member_call_expression`.
   *
   * ```text
   * ‹object› -> (‹name› | { ‹name› }) ‹arguments›
   * ```
   *
   * Required: `name`, `object`.
   * Optional: `arguments`.
   */
  memberCallExpression(input: Input.MemberCallExpression): Built<"member_call_expression">;
  /**
   * Builds a `method_declaration`.
   *
   * ```text
   * [‹attributes›] [(var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)…] function …
   * ```
   *
   * Required: `name`.
   * Optional: `attributes`, `body`, `parameters`, `returnType`, `children`.
   */
  methodDeclaration(input: Input.MethodDeclaration): Built<"method_declaration">;
  /**
   * A `name`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  name(text?: string): Built<"name">;
  /**
   * Builds a `named_label_statement`.
   *
   * ```text
   * name :
   * ```
   *
   * Required: `children`.
   */
  namedLabelStatement(
    input: Input.NamedLabelStatement | (Child<"name"> | Leaf | string)[],
  ): Built<"named_label_statement">;
  /**
   * Builds a `named_type`.
   *
   * ```text
   * (name | qualified_name | relative_name)
   * ```
   *
   * Required: `children`.
   */
  namedType(
    input: Input.NamedType | (Child<"name" | "qualified_name" | "relative_name"> | Leaf | string)[],
  ): Built<"named_type">;
  /**
   * Builds a `namespace_definition`.
   *
   * ```text
   * namespace (‹name› ; | [‹name›] ‹body›)
   * ```
   *
   * Optional: `body`, `name`.
   */
  namespaceDefinition(input?: Input.NamespaceDefinition): Built<"namespace_definition">;
  /**
   * Builds a `namespace_name`.
   *
   * ```text
   * name [\ name…]
   * ```
   *
   * Required: `children`.
   */
  namespaceName(
    input: Input.NamespaceName | (Child<"name"> | Leaf | string)[],
  ): Built<"namespace_name">;
  /**
   * Builds a `namespace_use_clause`.
   *
   * ```text
   * [‹type›] (name | qualified_name) [as ‹alias›]
   * ```
   *
   * Required: `children`.
   * Optional: `alias`, `type`.
   */
  namespaceUseClause(
    input: Input.NamespaceUseClause | (Child<"name" | "qualified_name"> | Leaf | string)[],
  ): Built<"namespace_use_clause">;
  /**
   * Builds a `namespace_use_declaration`.
   *
   * ```text
   * use (namespace_use_clause [, namespace_use_clause…] | [‹type›] namespace_name \ ‹body›) ;
   * ```
   *
   * Required: `children`.
   * Optional: `body`, `type`.
   */
  namespaceUseDeclaration(
    input: Input.NamespaceUseDeclaration | Child<"namespace_name" | "namespace_use_clause">[],
  ): Built<"namespace_use_declaration">;
  /**
   * Builds a `namespace_use_group`.
   *
   * ```text
   * { namespace_use_clause [, namespace_use_clause…] }
   * ```
   *
   * Required: `children`.
   */
  namespaceUseGroup(
    input: Input.NamespaceUseGroup | Child<"namespace_use_clause">[],
  ): Built<"namespace_use_group">;
  /**
   * Builds a `nowdoc`.
   *
   * ```text
   * <<< ' ‹identifier› ' (‹value› ‹text› | [‹value›]) ‹endTag›
   * ```
   *
   * Required: `endTag`, `identifier`.
   * Optional: `value`.
   */
  nowdoc(input: Input.Nowdoc): Built<"nowdoc">;
  /**
   * Builds a `nowdoc_body`.
   *
   * ```text
   * ‹text›
   * ```
   *
   * Required: `children`.
   */
  nowdocBody(
    input: Input.NowdocBody | (Child<"nowdoc_string"> | Leaf | string)[],
  ): Built<"nowdoc_body">;
  /**
   * A `null`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  null(text?: string): Built<"null">;
  /**
   * Builds a `nullsafe_member_access_expression`.
   *
   * ```text
   * ‹object› ?-> (‹name› | { ‹name› })
   * ```
   *
   * Required: `name`, `object`.
   */
  nullsafeMemberAccessExpression(
    input: Input.NullsafeMemberAccessExpression,
  ): Built<"nullsafe_member_access_expression">;
  /**
   * Builds a `nullsafe_member_call_expression`.
   *
   * ```text
   * ‹object› ?-> (‹name› | { ‹name› }) ‹arguments›
   * ```
   *
   * Required: `name`, `object`.
   * Optional: `arguments`.
   */
  nullsafeMemberCallExpression(
    input: Input.NullsafeMemberCallExpression,
  ): Built<"nullsafe_member_call_expression">;
  /**
   * Builds a `object_creation_expression`.
   *
   * ```text
   * (new (((name | qualified_name | relative_name) | ((variable_name | dynamic_variable_name) | subscript_expression | member_access_expression…
   * ```
   *
   * Optional: `children`.
   * Keywords: `new`.
   */
  objectCreationExpression(
    input?:
      | Input.ObjectCreationExpression
      | (
          | Child<
              | "anonymous_class"
              | "arguments"
              | "dynamic_variable_name"
              | "member_access_expression"
              | "name"
              | "nullsafe_member_access_expression"
              | "parenthesized_expression"
              | Kind.Expression
              | "qualified_name"
              | "relative_name"
              | "scoped_property_access_expression"
              | "subscript_expression"
              | "variable_name"
            >
          | Leaf
          | string
        )[],
  ): Built<"object_creation_expression">;
  /**
   * Builds a `optional_type`.
   *
   * ```text
   * ? (named_type | primitive_type)
   * ```
   *
   * Required: `children`.
   */
  optionalType(
    input: Input.OptionalType | (Child<"named_type" | "primitive_type"> | Leaf | string)[],
  ): Built<"optional_type">;
  /**
   * Builds a `pair`.
   *
   * ```text
   * foreach_pair
   * ```
   *
   * Required: `children`.
   */
  pair(
    input: Input.Pair | (Child<"by_ref" | Kind.Expression | "list_literal"> | Leaf | string)[],
  ): Built<"pair">;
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
   * A `primitive_type`, from its text.
   *
   * ```text
   * (array | bool | ‹text› | float | int | null | object | string)
   * ```
   */
  primitiveType(text?: string): Built<"primitive_type">;
  /**
   * Builds a `print_intrinsic`.
   *
   * ```text
   * print expression
   * ```
   *
   * Required: `children`.
   */
  printIntrinsic(
    input: Input.PrintIntrinsic | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"print_intrinsic">;
  /**
   * Builds a `program`.
   *
   * ```text
   * [php_tag] [statement…] [php_end_tag]
   * ```
   *
   * Optional: `children`.
   */
  program(
    input?: Input.Program | (Child<"php_end_tag" | "php_tag" | Kind.Statement> | Leaf | string)[],
  ): Built<"program">;
  /**
   * Builds a `property_declaration`.
   *
   * ```text
   * [‹attributes›] (var_modifier | visibility_modifier | static_modifier | final_modifier | abstract_modifier | readonly_modifier)… [‹type›] pr…
   * ```
   *
   * Optional: `attributes`, `type`, `children`.
   */
  propertyDeclaration(
    input?:
      | Input.PropertyDeclaration
      | (
          | Child<
              | "abstract_modifier"
              | "final_modifier"
              | "property_element"
              | "property_hook_list"
              | "readonly_modifier"
              | "static_modifier"
              | "var_modifier"
              | "visibility_modifier"
            >
          | Leaf
          | string
        )[],
  ): Built<"property_declaration">;
  /**
   * Builds a `property_element`.
   *
   * ```text
   * ‹name› [= ‹defaultValue›]
   * ```
   *
   * Required: `name`.
   * Optional: `defaultValue`.
   */
  propertyElement(input: Input.PropertyElement): Built<"property_element">;
  /**
   * Builds a `property_hook`.
   *
   * ```text
   * [‹attributes›] [‹final›] [‹referenceModifier›] name [‹parameters›] (=> ‹body› ; | ‹body› | ;)
   * ```
   *
   * Required: `children`.
   * Optional: `attributes`, `body`, `final`, `parameters`, `referenceModifier`.
   */
  propertyHook(
    input: Input.PropertyHook | (Child<"name"> | Leaf | string)[],
  ): Built<"property_hook">;
  /**
   * Builds a `property_hook_list`.
   *
   * ```text
   * { [property_hook…] }
   * ```
   *
   * Optional: `children`.
   */
  propertyHookList(
    input?: Input.PropertyHookList | Child<"property_hook">[],
  ): Built<"property_hook_list">;
  /**
   * Builds a `property_promotion_parameter`.
   *
   * ```text
   * [‹attributes›] ‹visibility› [‹readonly›] [‹type›] ‹name› [= ‹defaultValue›] [property_hook_list]
   * ```
   *
   * Required: `name`, `visibility`.
   * Optional: `attributes`, `defaultValue`, `readonly`, `type`, `children`.
   */
  propertyPromotionParameter(
    input: Input.PropertyPromotionParameter,
  ): Built<"property_promotion_parameter">;
  /**
   * Builds a `qualified_name`.
   *
   * ```text
   * ‹prefix› name
   * ```
   *
   * Required: `prefix`, `children`.
   */
  qualifiedName(input: Input.QualifiedName): Built<"qualified_name">;
  /**
   * A `readonly_modifier`, from its text.
   *
   * ```text
   * readonly
   * ```
   */
  readonlyModifier(text?: string): Built<"readonly_modifier">;
  /**
   * Builds a `reference_assignment_expression`.
   *
   * ```text
   * ‹left› = & ‹right›
   * ```
   *
   * Required: `left`, `right`.
   */
  referenceAssignmentExpression(
    input: Input.ReferenceAssignmentExpression,
  ): Built<"reference_assignment_expression">;
  /**
   * A `reference_modifier`, from its text.
   *
   * ```text
   * &
   * ```
   */
  referenceModifier(text?: string): Built<"reference_modifier">;
  /**
   * Builds a `relative_name`.
   *
   * ```text
   * ‹prefix› name
   * ```
   *
   * Required: `prefix`, `children`.
   */
  relativeName(input: Input.RelativeName): Built<"relative_name">;
  /**
   * A `relative_scope`, from its text.
   *
   * ```text
   * (self | parent | static)
   * ```
   */
  relativeScope(text?: string): Built<"relative_scope">;
  /**
   * Builds a `require_expression`.
   *
   * ```text
   * require expression
   * ```
   *
   * Required: `children`.
   */
  requireExpression(
    input: Input.RequireExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"require_expression">;
  /**
   * Builds a `require_once_expression`.
   *
   * ```text
   * require_once expression
   * ```
   *
   * Required: `children`.
   */
  requireOnceExpression(
    input: Input.RequireOnceExpression | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"require_once_expression">;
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
   * Builds a `scoped_call_expression`.
   *
   * ```text
   * ‹scope› :: (‹name› | { ‹name› }) ‹arguments›
   * ```
   *
   * Required: `name`, `scope`.
   * Optional: `arguments`.
   */
  scopedCallExpression(input: Input.ScopedCallExpression): Built<"scoped_call_expression">;
  /**
   * Builds a `scoped_property_access_expression`.
   *
   * ```text
   * ‹scope› :: ‹name›
   * ```
   *
   * Required: `name`, `scope`.
   */
  scopedPropertyAccessExpression(
    input: Input.ScopedPropertyAccessExpression,
  ): Built<"scoped_property_access_expression">;
  /**
   * Builds a `sequence_expression`.
   *
   * ```text
   * expression , (sequence_expression | expression)
   * ```
   *
   * Required: `children`.
   */
  sequenceExpression(
    input:
      | Input.SequenceExpression
      | (Child<Kind.Expression | "sequence_expression"> | Leaf | string)[],
  ): Built<"sequence_expression">;
  /**
   * Builds a `shell_command_expression`.
   *
   * ```text
   * ` [(escape_sequence | variable_name string_content | string_content | (member_access_expression | (variable_name | dynamic_variable_name) |…
   * ```
   *
   * Optional: `children`.
   */
  shellCommandExpression(
    input?:
      | Input.ShellCommandExpression
      | (
          | Child<
              | "dynamic_variable_name"
              | "escape_sequence"
              | Kind.Expression
              | "member_access_expression"
              | "string_content"
              | "subscript_expression"
              | "variable_name"
            >
          | Leaf
          | string
        )[],
  ): Built<"shell_command_expression">;
  /**
   * Builds a `simple_parameter`.
   *
   * ```text
   * [‹attributes›] [‹type›] [‹referenceModifier›] ‹name› [= ‹defaultValue›]
   * ```
   *
   * Required: `name`.
   * Optional: `attributes`, `defaultValue`, `referenceModifier`, `type`.
   */
  simpleParameter(input: Input.SimpleParameter): Built<"simple_parameter">;
  /**
   * A `static_modifier`, from its text.
   *
   * ```text
   * static
   * ```
   */
  staticModifier(text?: string): Built<"static_modifier">;
  /**
   * Builds a `static_variable_declaration`.
   *
   * ```text
   * ‹name› [= ‹value›]
   * ```
   *
   * Required: `name`.
   * Optional: `value`.
   */
  staticVariableDeclaration(
    input: Input.StaticVariableDeclaration,
  ): Built<"static_variable_declaration">;
  /**
   * Builds a `string`.
   *
   * ```text
   * (‹text› | ') [(escape_sequence | string_content)…] '
   * ```
   *
   * Optional: `children`.
   */
  string(
    input?: Input.String | (Child<"escape_sequence" | "string_content"> | Leaf | string)[],
  ): Built<"string">;
  /**
   * A `string_content`, from its text.
   *
   * ```text
   * ‹text›…
   * ```
   */
  stringContent(text?: string): Built<"string_content">;
  /**
   * Builds a `subscript_expression`.
   *
   * ```text
   * variable_name [ (integer | unary_op_expression | name | variable_name) ]
   * ```
   *
   * Required: `children`.
   */
  subscriptExpression(
    input:
      | Input.SubscriptExpression
      | (
          | Child<
              | "array_creation_expression"
              | "class_constant_access_expression"
              | "dynamic_variable_name"
              | "encapsed_string"
              | Kind.Expression
              | "function_call_expression"
              | "heredoc"
              | "integer"
              | "member_access_expression"
              | "member_call_expression"
              | "name"
              | "nowdoc"
              | "nullsafe_member_access_expression"
              | "nullsafe_member_call_expression"
              | "object_creation_expression"
              | "parenthesized_expression"
              | "qualified_name"
              | "relative_name"
              | "scoped_call_expression"
              | "scoped_property_access_expression"
              | "string"
              | "subscript_expression"
              | "variable_name"
            >
          | Leaf
          | string
        )[],
  ): Built<"subscript_expression">;
  /**
   * Builds a `switch_block`.
   *
   * ```text
   * ({ [(case_statement | default_statement)…] } | : [(case_statement | default_statement)…] endswitch ;)
   * ```
   *
   * Optional: `children`.
   * Keywords: `endswitch`.
   */
  switchBlock(
    input?: Input.SwitchBlock | Child<"case_statement" | "default_statement">[],
  ): Built<"switch_block">;
  /**
   * Builds a `switch_statement`.
   *
   * ```text
   * switch ‹condition› ‹body›
   * ```
   *
   * Required: `body`, `condition`.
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
   * Builds a `trait_declaration`.
   *
   * ```text
   * [‹attributes›] trait ‹name› ‹body›
   * ```
   *
   * Required: `name`.
   * Optional: `attributes`, `body`.
   */
  traitDeclaration(input: Input.TraitDeclaration): Built<"trait_declaration">;
  /**
   * Builds a `try_statement`.
   *
   * ```text
   * try ‹body› (catch_clause | finally_clause)…
   * ```
   *
   * Required: `children`.
   * Optional: `body`.
   */
  tryStatement(
    input: Input.TryStatement | Child<"catch_clause" | "finally_clause">[],
  ): Built<"try_statement">;
  /**
   * Builds a `type_list`.
   *
   * ```text
   * named_type [| named_type…]
   * ```
   *
   * Required: `children`.
   */
  typeList(input: Input.TypeList | Child<"named_type">[]): Built<"type_list">;
  /**
   * Builds a `unary_op_expression`.
   *
   * ```text
   * ‹operator› ‹argument›
   * ```
   *
   * Optional: `argument`, `operator`, `children`.
   */
  unaryOpExpression(
    input?: Input.UnaryOpExpression | (Child<"integer"> | Leaf | string)[],
  ): Built<"unary_op_expression">;
  /**
   * Builds a `union_type`.
   *
   * ```text
   * (optional_type | named_type | primitive_type) [| (optional_type | named_type | primitive_type)…]
   * ```
   *
   * Required: `children`.
   */
  unionType(
    input:
      | Input.UnionType
      | (Child<"named_type" | "optional_type" | "primitive_type"> | Leaf | string)[],
  ): Built<"union_type">;
  /**
   * Builds a `unset_statement`.
   *
   * ```text
   * unset ( (cast_expression | ((variable_name | dynamic_variable_name) | subscript_expression | member_access_expression | nullsafe_member_acc…
   * ```
   *
   * Required: `children`.
   */
  unsetStatement(
    input:
      | Input.UnsetStatement
      | Child<
          | "cast_expression"
          | "dynamic_variable_name"
          | "function_call_expression"
          | "member_access_expression"
          | "member_call_expression"
          | "nullsafe_member_access_expression"
          | "nullsafe_member_call_expression"
          | "scoped_call_expression"
          | "scoped_property_access_expression"
          | "subscript_expression"
          | "variable_name"
        >[],
  ): Built<"unset_statement">;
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
   * Builds a `use_as_clause`.
   *
   * ```text
   * (class_constant_access_expression | name) as ([visibility_modifier] name | visibility_modifier [name])
   * ```
   *
   * Required: `children`.
   */
  useAsClause(
    input:
      | Input.UseAsClause
      | (
          | Child<"class_constant_access_expression" | "name" | "visibility_modifier">
          | Leaf
          | string
        )[],
  ): Built<"use_as_clause">;
  /**
   * Builds a `use_declaration`.
   *
   * ```text
   * use (name | qualified_name | relative_name) [, (name | qualified_name | relative_name)…] (use_list | ;)
   * ```
   *
   * Optional: `children`.
   */
  useDeclaration(
    input?:
      | Input.UseDeclaration
      | (Child<"name" | "qualified_name" | "relative_name" | "use_list"> | Leaf | string)[],
  ): Built<"use_declaration">;
  /**
   * Builds a `use_instead_of_clause`.
   *
   * ```text
   * class_constant_access_expression insteadof name
   * ```
   *
   * Required: `children`.
   */
  useInsteadOfClause(
    input:
      | Input.UseInsteadOfClause
      | (Child<"class_constant_access_expression" | "name"> | Leaf | string)[],
  ): Built<"use_instead_of_clause">;
  /**
   * Builds a `use_list`.
   *
   * ```text
   * { [(use_instead_of_clause | use_as_clause) ;…] }
   * ```
   *
   * Optional: `children`.
   */
  useList(
    input?: Input.UseList | Child<"use_as_clause" | "use_instead_of_clause">[],
  ): Built<"use_list">;
  /**
   * Builds a `variable_name`.
   *
   * ```text
   * $ name
   * ```
   *
   * Required: `children`.
   */
  variableName(
    input: Input.VariableName | (Child<"name"> | Leaf | string)[],
  ): Built<"variable_name">;
  /**
   * Builds a `variadic_parameter`.
   *
   * ```text
   * [‹attributes›] [‹type›] [‹referenceModifier›] ... ‹name›
   * ```
   *
   * Required: `name`.
   * Optional: `attributes`, `referenceModifier`, `type`.
   */
  variadicParameter(input: Input.VariadicParameter): Built<"variadic_parameter">;
  /**
   * A `variadic_placeholder`, from its text.
   *
   * ```text
   * ...
   * ```
   */
  variadicPlaceholder(text?: string): Built<"variadic_placeholder">;
  /**
   * Builds a `variadic_unpacking`.
   *
   * ```text
   * ... expression
   * ```
   *
   * Required: `children`.
   */
  variadicUnpacking(
    input: Input.VariadicUnpacking | (Child<Kind.Expression> | Leaf | string)[],
  ): Built<"variadic_unpacking">;
  /**
   * Builds a `visibility_modifier`.
   *
   * ```text
   * (public | protected | private) [ operation ]
   * ```
   *
   * Optional: `children`.
   * Keywords: `private`, `protected`, `public`.
   */
  visibilityModifier(
    input?: Input.VisibilityModifier | (Child<"operation"> | Leaf | string)[],
  ): Built<"visibility_modifier">;
  /**
   * Builds a `while_statement`.
   *
   * ```text
   * while ‹condition› (‹body› | ‹body› endwhile ;)
   * ```
   *
   * Required: `body`, `condition`.
   * Keywords: `endwhile`.
   */
  whileStatement(input: Input.WhileStatement): Built<"while_statement">;
  /**
   * Builds a `yield_expression`.
   *
   * ```text
   * (yield [array_element_initializer] | yield from expression)
   * ```
   *
   * Optional: `children`.
   * Keywords: `yield`.
   */
  yieldExpression(
    input?:
      | Input.YieldExpression
      | (Child<"array_element_initializer" | Kind.Expression> | Leaf | string)[],
  ): Built<"yield_expression">;
  /**
   * A `bottom_type`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  bottomType(text?: string): Built<"bottom_type">;
  /**
   * A `comment`, from its text.
   *
   * ```text
   * ((// | ‹text›) [‹text›…] [‹text›] | # | /* ‹text› /)
   * ```
   */
  comment(text?: string): Built<"comment">;
  /**
   * A `escape_sequence`, from its text.
   *
   * ```text
   * \ (n | r | t | v | e | f | \ | ‹text› | " | `)
   * ```
   */
  escapeSequence(text?: string): Built<"escape_sequence">;
  /**
   * A `float`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  float(text?: string): Built<"float">;
  /** A `heredoc_end`, from its text. */
  heredocEnd(text?: string): Built<"heredoc_end">;
  /** A `heredoc_start`, from its text. */
  heredocStart(text?: string): Built<"heredoc_start">;
  /**
   * A `integer`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  integer(text?: string): Built<"integer">;
  /** A `nowdoc_string`, from its text. */
  nowdocString(text?: string): Built<"nowdoc_string">;
  /**
   * A `operation`, from its text.
   *
   * ```text
   * name
   * ```
   */
  operation(text?: string): Built<"operation">;
  /**
   * A `php_end_tag`, from its text.
   *
   * ```text
   * ?>
   * ```
   */
  phpEndTag(text?: string): Built<"php_end_tag">;
  /**
   * A `php_tag`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  phpTag(text?: string): Built<"php_tag">;
  /**
   * A `var_modifier`, from its text.
   *
   * ```text
   * ‹text›
   * ```
   */
  varModifier(text?: string): Built<"var_modifier">;
}
