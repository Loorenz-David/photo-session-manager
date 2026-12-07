// CR9 (corrections master plan §4.10, §5 RE): the property-rule editor's commands. Every write
// returns the template's whole rule list (in list order); the editor replaces its list with it.
import { commands, type RuleConditionDto_Serialize, type RuleDto_Serialize, type RuleFieldDto_Serialize, type RuleShotDto_Serialize } from './bindings';
import { unwrap } from './sessions';
import type { Presets } from './templates';

/** CR19 NC1: `greater_than` and `less_than` beside CR17's seven. */
export type RuleTest = 'any_of' | 'yes' | 'no' | 'is' | 'at_least' | 'at_most' | 'between' | 'greater_than' | 'less_than';
export type RuleCondition = RuleConditionDto_Serialize;
export type RuleShot = RuleShotDto_Serialize;
export type Rule = RuleDto_Serialize;
/** CR25 CU2: with `default_unit`, the unit a new condition on a measured field starts in. */
export type RuleField = RuleFieldDto_Serialize;
/** One condition as the editor saves it (the property's integration and kind are the definition's). */
export type ConditionInput = { key: string; test: RuleTest; values: string[]; unit: string | null };

export async function templateRulesList(templateId: number): Promise<Rule[]> { return unwrap(await commands.templateRulesList(templateId)); }
export async function templateRuleAdd(templateId: number): Promise<Rule[]> { return unwrap(await commands.templateRuleAdd(templateId)); }
export async function templateRuleDelete(ruleId: number): Promise<Rule[]> { return unwrap(await commands.templateRuleDelete(ruleId)); }
export async function templateRulesReorder(templateId: number, ids: number[]): Promise<Rule[]> { return unwrap(await commands.templateRulesReorder(templateId, ids)); }
/** Blank text goes back to the name written from the conditions. */
export async function templateRuleNameSet(ruleId: number, name: string): Promise<Rule[]> { return unwrap(await commands.templateRuleNameSet(ruleId, name)); }
export async function templateRuleConditionsSet(ruleId: number, conditions: ConditionInput[]): Promise<Rule[]> {
  return unwrap(await commands.templateRuleConditionsSet(ruleId, conditions));
}
/**
 * CU3 (CR25): the unit picker of condition `index`: `condition` (its values typed in `fromUnit`, its new unit) replaces
 * it; the core converts the numbers (no unit factor lives in TypeScript).
 */
export async function templateRuleConditionUnitSet(ruleId: number, index: number, condition: ConditionInput, fromUnit: string): Promise<Rule[]> {
  return unwrap(await commands.templateRuleConditionUnitSet(ruleId, index, condition, fromUnit));
}
/** A type shot as the rule should have it; only the fields that differ from the type's are stored. */
export async function templateRuleShotSet(ruleId: number, containerId: number, change: { left_out: boolean } & Presets, requestId?: string): Promise<Rule[]> {
  return unwrap(await commands.templateRuleShotSet(ruleId, containerId, change, requestId ?? null));
}
export async function templateRuleShotAdd(ruleId: number, source: string | null): Promise<Rule[]> { return unwrap(await commands.templateRuleShotAdd(ruleId, source)); }
export async function templateRuleShotRemove(shotId: number): Promise<Rule[]> { return unwrap(await commands.templateRuleShotRemove(shotId)); }
export async function templateRuleShotExampleSet(shotId: number, source: string): Promise<Rule[]> { return unwrap(await commands.templateRuleShotExampleSet(shotId, source)); }
export async function templateRuleShotPresetsSet(shotId: number, presets: Presets, requestId?: string): Promise<Rule[]> { return unwrap(await commands.templateRuleShotPresetsSet(shotId, presets, requestId ?? null)); }
export async function templateRuleShotLabelSet(shotId: number, name: string, description: string, requestId?: string): Promise<Rule[]> {
  return unwrap(await commands.templateRuleShotLabelSet(shotId, name, description, requestId ?? null));
}
/** CR20 OP3 "Replace photo" on a type shot in a set: a copy of `path` is the set's own example. */
export async function templateRuleTypeExampleSet(ruleId: number, containerId: number, path: string): Promise<Rule[]> {
  return unwrap(await commands.templateRuleTypeExampleSet(ruleId, containerId, path));
}
/** CR20 OP3 "Use the Original's photo": the set's own example of a type shot goes. */
export async function templateRuleTypeExampleReset(ruleId: number, containerId: number, requestId?: string): Promise<Rule[]> {
  return unwrap(await commands.templateRuleTypeExampleReset(ruleId, containerId, requestId ?? null));
}
/** CR20 OP3: a set's own name and description of a type shot (blank → the Original's). */
export async function templateRuleTypeLabelSet(ruleId: number, containerId: number, name: string, description: string, requestId?: string): Promise<Rule[]> {
  return unwrap(await commands.templateRuleTypeLabelSet(ruleId, containerId, name, description, requestId ?? null));
}
/** `ids`: every shown shot id (left-out ones included) in the new order. */
export async function templateRuleShotsOrderSet(ruleId: number, shooting: boolean, ids: number[], requestId?: string): Promise<Rule[]> {
  return unwrap(await commands.templateRuleShotsOrderSet(ruleId, shooting, ids, requestId ?? null));
}
/** CR10: the set follows the Original's order again in that order ("Use the Original's order"). */
export async function templateRuleOrderReset(ruleId: number, shooting: boolean, requestId?: string): Promise<Rule[]> {
  return unwrap(await commands.templateRuleOrderReset(ruleId, shooting, requestId ?? null));
}
/** The properties a rule of this item type may test (the editor's property picker). */
export async function templateRuleFields(itemType: string): Promise<RuleField[]> { return unwrap(await commands.templateRuleFields(itemType)); }
/** NS: the properties the type's rules use, in rule then condition order. */
export async function templateRuleKeys(itemType: string): Promise<string[]> { return unwrap(await commands.templateRuleKeys(itemType)); }
