// The Settings kit (book 08E VA-D1; master_plan_settings.md §4.1, §5 KT): the one set of containers and controls every
// Settings page is composed from. A page never defines a variant of a part; a missing need extends the part here.
import './kit.css';

export { QuietButton, PrimaryButton, DangerTextButton } from './buttons';
export { QuietSelect } from './QuietSelect';
export { FieldSelect } from './FieldSelect';
export type { SelectOption } from './QuietSelect';
export { Segmented } from './Segmented';
export { Switch } from './Switch';
export { Menu, type MenuItem } from './Menu';
export { Avatar } from './Avatar';
export { Disclosure } from './Disclosure';
export { Dialog } from './Dialog';
export { FormGrid } from './FormGrid';
export { PageHeader } from './PageHeader';
export { SaveStatus } from './SaveStatus';
export { StatusPill, type StatusTone } from './StatusPill';
export { SecretField } from './SecretField';
export { UndoButton } from './UndoButton';
export { NOT_MADE, useSaveStatus, type SaveState, type SaveStatusHandle } from './useSaveStatus';
export { useUndoStack, type UndoEntry, type UndoStack } from './useUndoStack';
export { ItemList, type ItemDot, type ItemRow } from './ItemList';
export { CanvasStage } from './CanvasStage';
export { ShotChoice } from './ShotChoice';
export { SettingsNav, type Level2, type Level2Item, type NavItem } from './SettingsNav';
export { SettingsShell } from './SettingsShell';
export { Assistant } from './Assistant';
export { AssistantProvider, registerAssistant, useAssistant, useAssistantRegistration, type AssistantItem, type Registration } from './AssistantProvider';
