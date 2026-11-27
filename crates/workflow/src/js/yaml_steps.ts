// `codemod-internal:yaml-steps`: steps of workflow.yaml that workflow.ts has
// no public function for. The translation of a workflow.yaml imports them;
// only runs of a workflow.yaml have this module.

import { yamlTasks } from "codemod-internal:orchestrator";

export const { installSkill } = yamlTasks;
