// CR11 (corrections master plan §4.12, §5 CP): the side-by-side comparison's commands, an editor aid.
// Every call returns the template's whole comparison list (in (set, shot) order; `rule_id` null = the Original).
import { commands, type ComparisonDto_Serialize } from './bindings';
import { unwrap } from './sessions';

export type Comparison = ComparisonDto_Serialize;

export async function templateComparisonsList(templateId: number): Promise<Comparison[]> {
  return unwrap(await commands.templateComparisonsList(templateId));
}
/** The card (`ruleId` null = the Original) compares with another shot of this or another item's template (set or Original). */
export async function templateComparisonSet(templateId: number, ruleId: number | null, containerId: number,
  otherTemplateId: number, otherRuleId: number | null, otherContainerId: number): Promise<Comparison[]> {
  return unwrap(await commands.templateComparisonSet(templateId, ruleId, containerId, otherTemplateId, otherRuleId, otherContainerId));
}
export async function templateComparisonRemove(templateId: number, ruleId: number | null, containerId: number): Promise<Comparison[]> {
  return unwrap(await commands.templateComparisonRemove(templateId, ruleId, containerId));
}
