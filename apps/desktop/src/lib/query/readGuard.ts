/**
 * QC8 (`master_plan_corrections.md` §5 QC8; book 11 rule 7 "a check in the test suite refuses a screen that reads the
 * app's data around the client"): the read guard's scanner, pure over `{ path, text }` sources (paths relative to
 * `apps/desktop/src`, e.g. `features/form/FormDialog.tsx`). `classify` checks that every exported function of
 * `services/*.ts` is in exactly one class; `readsAround` finds every import of a READ function (named, aliased, through a
 * namespace import or an `import()`), or of `commands` from `services/bindings`, in a file of the window outside
 * `lib/query/`, `services/`, `phone/`, `test/` and `__tests__/`, unless `(file, name)` is in `ALLOW` with a reason; an
 * `ALLOW` entry with no reason, or whose import no longer exists, is a finding too. `cr30_read_guard.test.ts` runs it over
 * the repository and over planted sources (rule 15: a guard ships with proof that it can fail). CR31: the phone's page
 * has its own list (`PHONE_CLASSES`, the exports of `phone/api.ts`) and scope (`phone/` outside `phone/query.ts`):
 * `phoneReadsAround`, `classifyPhone`.
 */
import ts from 'typescript';

export type Source = { path: string; text: string };
export type ReadClass = 'READ' | 'ON_DEMAND' | 'ACTION' | 'HELPER' | 'EVENT';
export type ClassTable = Record<ReadClass, readonly string[]>;
export type Allowed = { file: string; name: string; reason: string };

/**
 * Every exported function of `services/*.ts`, in exactly one class (QC8). READ: a read of the app's data (through
 * `lib/query` only). ON_DEMAND: an answer to a person's request that only the asking dialog shows, or one that must be
 * fresh each time; never kept. ACTION: a write or a step of the Mac (a command with an effect, a picker dialog, a paid
 * search). HELPER: pure code beside the commands. EVENT: a subscription to the Mac's messages.
 */
export const CLASSES: ClassTable = {
  READ: [
    'viewExampleGet', 'viewExampleSources', 'viewExampleOutline', 'viewLinesOnExample', 'viewDrafts', 'viewAssistantStatus', 'viewTryCandidates',
    'illustratorRedoStatus', // DS9: Redo published drawings (`qk.illustratorRedo()`)
    // DS9: `publishPreview` also brings the sessions' drawings to the present plan before it answers; asking twice changes nothing.
    'viewExampleCrossings', // CR40 (XG9): the lines that cross on the example drawing
    'getForm', 'listDefinitions', 'getPreset', 'cameraStatus', 'cameraTakeBackAvailability', 'cameraSupportGet', 'cameraFtpPasswordGet',
    'cameraFtpAddress', 'cameraFingerprintPending', 'cameraHelperLog', 'integrationKind', 'dimensionGuideGet', 'dimensionGuideFields',
    'dimensionGuideDimensionUsage', 'dimensionGuideSetGet', 'dimensionGuideShots', 'dimensionGuideDrawnAt', 'searchItems', 'listItemTypes', 'conversationsSettingsGet',
    'conversationsList', 'conversationsCounts', 'conversationsSessionBadges', 'conversationGet', 'conversationThread', 'conversationAttachable',
    'illustrationsList', 'illustrationPointsGet', 'illustratorExamples', 'illustratorSettingsGet', 'getHealth', 'getAppPaths', 'historyGet',
    'getRetentionDays', 'getSessionView', 'phonePairingsList', 'phoneServerStatus', 'labelsStatus', 'labelsList', 'labelsSummary',
    'stockLocations', 'stockDefaultGet', 'itemStockGet', 'researchSpending', 'researchStatus', 'researchOverview', 'researchSecretsState',
    'getRemote', 'publishPreview', 'publishPagePhotos', 'publishActivity', 'notificationsList', 'getSettings', 'templateRulesList',
    'templateRuleFields', 'templateRuleKeys', 'sessionRow', 'listSessions', 'sessionsPage', 'activeSession', 'templateComparisonsList',
    'getStorage', 'listStyles', 'writerStatus', 'writerSettingsGet', 'getTemplateView', 'listTemplates', 'getTemplate', 'savedPages',
    'sourceField', 'researchMatches', 'lensResults',
    // CR30·U4: a read QC8's list missed (the "What research saw" note, `ProductNote`); read through `lib/query` too.
    'writerNote',
    'measuringGet', 'measuringProperties', 'tapeGet', 'tapeCandidates',
    'workSettingsGet', // MG1: Settings → Manager (key `['work','settings']`)
    'workState', // MG3: the time indicator's state (key `['work','state']`)
    'workItem', // MG6: whether the correction is offered (key `['work','item',sessionId]`)
    'measuringDrawingsGet', // MTC2: the run's drawings, read once per run
    'trustRecords', // UCi: each trusted field's record (Settings › Research and Writer, UCj)
    'illustrationFrameGet', // UCe: a drawing's framing and unframed layer (key `['illustration',id,'frame']`)
    'developGet', // NE5: a photo's source and its two Adjusted renderings (key `['develop',photoId]`)
    'developControls', // NE8: the control registry for the sliders (key `['develop','controls']`)
    'readinessGet', // NE14: the native development readiness report
    'looksList', 'lookGet', 'baselinesList', // NE10: Settings › Looks (keys `qk.looks()`, `qk.look(id)`, `qk.baselines()`)
    'studioGet', // SC1: the studio: the active set, its wide plate, the arm (key `qk.studio()`)
    'cleanupGet', // SC4: a photo's clean-up as decided (key `qk.cleanup(photoId)`)
  ],
  ON_DEMAND: [
    'viewExampleRender',
    'sessionDeletePreview', // what a delete would remove, shown only in the asking dialog
    'sessionFilesMisplaced', // checked fresh each time the session's menu asks
    'nextSku', // a new SKU must be fresh each time (two dialogs never share one)
    'searchItemsShop', // the shop's search, answered only to the asking dialog
    'readShopValues', // the shop's current values, read at the person's request
    'labelsCheck', // the labels' check before a print, fresh each time
    'labelsPreview', // the print preview, shown only in the asking dialog
    'writerPreview', // the writer's preview, made at the person's request
    'cameraTestConnection', // a test of the camera's connection, fresh each time
    'conversationsTest', // a test of Pricing's connection, fresh each time
    'workTest', 'workWorkers', 'workPauseReasons', // MG1: Manager's answers, fresh each time
    'searchItemsSupplier', // MG6: Manager's items for the box's text (only the asking dialog shows them)
    'foldItemsSupplier', 'itemsSupplierImage', // MG6: the fold of the box's lists; a hit's image from memory
    'workCorrectionGet', // MG6: the correction's state (only its dialog shows it)
    'illustrationRender', // a drawing rendered for the asking view
    'illustrationReferenceRender', // a reference drawing rendered for the asking view
  ],
  ACTION: [
    'viewExampleMake', 'viewExampleUse', 'viewDraftAdd', 'viewDraftUpdate', 'viewDraftRemove', 'viewDraftConfirm', 'viewLineMove',
    'viewSetupAsk', 'viewSetupAnswer', 'viewSetupByHand', 'viewSetupFix', 'viewTryOn',
    'setAttributeValue', 'clearAttribute', 'acceptSuggestion', 'resolveConflict', 'acceptAllSuggestions', 'setPreset', 'updateIdentity',
    'setFieldDefault', 'addSavedValue', 'removeSavedValue', 'fillDefaults',
    'cameraRetry', 'cameraCapture', 'cameraReconnect', 'cameraFilesNotReceivedDismiss', 'cameraTakeBack', 'cameraSupportInstall', 'cameraSecretsSet',
    'cameraFtpPasswordGenerate', 'cameraFingerprintConfirm', 'cameraFingerprintReject',
    'setComposition', 'resetComposition', 'setExposureComposition', 'resetExposureComposition', 'applyComposition', 'composePreview',
    'conversationsSettingsSave', 'conversationsKeySet', 'conversationMarkRead', 'conversationReply', 'conversationRetry', 'conversationDiscard',
    'conversationMarkAnswered',
    'workSettingsSave', 'workKeySet', 'workKeyClear', 'workPhotographerSet', // MG1: Settings → Manager
    'workTargetReport', 'workInput', 'workContinue', // MG3: the window's two reports (WR), Continue / Track here
    'workWakeRetry', 'workTestStop', // MG4: Try again; Test connection's page closed
    'searchItemsSupplierStop', // MG6: the New session dialog closed (drops the kept answer)
    'itemPickSupplier', // MG6: a Manager hit picked (an item reused, adopted or created, then linked)
    'workCorrect', 'workCorrectionStop', // MG6: "Mark time as wrong" pressed; its dialog closed
    'dimensionGuideDimensionAdd', 'dimensionGuideDimensionUpdate', 'dimensionGuideDimensionRemove', 'dimensionGuideDimensionsReorder',
    'dimensionGuideViewAdd', 'dimensionGuideViewUpdate', 'dimensionGuideViewDrawnAtSet', 'dimensionGuideSetViewDrawnAtSet', 'dimensionGuideViewRemove', 'dimensionGuideViewsReorder', 'dimensionGuideLineAdd',
    'dimensionGuideLineSet', 'dimensionGuideLineRemove', 'dimensionGuideReferenceRemove', 'dimensionGuideSetLeaveOut', 'dimensionGuideSetRestore',
    'dimensionGuideSetDimensionAdd', 'dimensionGuideSetViewAdd', 'dimensionGuideSetViewUpdate', 'dimensionGuideSetLineAdd', 'dimensionGuideSetLineSet',
    'dimensionGuideDimensionField', 'dimensionGuideSetDimensionField', 'dimensionGuideLineSumAdd', 'dimensionGuideSetLineSumAdd',
    'runExport', 'openExportFolder',
    'historyUndo', 'historyRedo', 'editMenuSet',
    'illustrationApprove', 'illustrationUnapprove', 'illustrationRemove', 'illustrationDraw', 'illustrationShotChoose', 'illustrationShotFollow', 'illustrationRedraw', 'illustrationCancel',
    'illustrationCancelSource', 'illustrationUseOther', 'illustrationPointsSet', 'illustrationPointsReset', 'illustrationNotOnPiece', 'illustrationShowAgain', 'illustrationSendBack',
    'illustrationTapPiece', 'illustrationKeepAsGuide', 'illustratorExampleAdd', 'pickStyleExample', 'illustratorSettingsSave',
    'illustratorRedoPublished', // DS9: starts Redo published drawings
    'illustrationFrameSet', 'illustrationFrameClear', // UCe: store or clear a drawing's framing
    'createItem', 'setItemType', 'refreshItem', 'adoptItem',
    'labelsSelectAll', 'labelsOpen', 'labelsGenerate', 'labelsPartial', 'labelsDownload',
    'phonePairingCreate', 'phonePairingRename', 'phonePairingRevoke',
    'classifyPhoto', 'reorderPhoto', 'deletePhoto', 'movePhotos', 'copyPhotos', 'importPhotos', 'assignUnassigned', 'pickImportFiles',
    'setPreviewFocus',
    'publishConfirm', 'publishRetry', 'publishCancel',
    'refreshRemote', 'bringBack',
    'runResearch', 'researchRunMany', 'setResearchSecrets', 'resetResearchSettings', 'addResearchSite', 'removeResearchSite',
    'reorderResearchSites', 'exportResearch',
    'setKeepFiles', 'setRetentionDays',
    'screenShown',
    'openSearchWindow', 'openSearchWindowOnUrl', 'keepLink', 'placeBrowser', 'goTo', 'browserStep', 'zoomPage', 'closeTab', 'startLens',
    'giveUpLens', 'readSelection', 'visualSearch', 'savePage', 'removePage', 'putText', 'putValue', 'putBack', 'openAiReview', 'askAi',
    'createSession', 'activateSession', 'deactivateSession', 'arrangeNext', 'deleteSession', 'fixSessionFiles', 'keepPublished',
    'saveSettings', 'saveResearchSettings', 'pickFolder', 'pickSessionFile', 'pickArchive',
    'stockDefaultSet', 'itemStockSet',
    'setMinFreeGb',
    'templateComparisonSet', 'templateComparisonRemove',
    'templateRuleAdd', 'templateRuleDelete', 'templateRulesReorder', 'templateRuleNameSet', 'templateRuleConditionsSet',
    'templateRuleConditionUnitSet', 'templateRuleShotSet', 'templateRuleShotAdd', 'templateRuleShotRemove', 'templateRuleShotExampleSet',
    'templateRuleShotPresetsSet', 'templateRuleShotLabelSet', 'templateRuleTypeExampleSet', 'templateRuleTypeExampleReset',
    'templateRuleTypeLabelSet', 'templateRuleShotsOrderSet', 'templateRuleOrderReset',
    'templateDrop', 'templateBack', 'templateShiftBack', 'createTemplate', 'deleteTemplate', 'addContainer', 'removeContainer', 'setExample',
    'reorderContainers', 'setShootingOrder', 'setPresets', 'pickExampleFiles', 'setLabel',
    'writerLookAgain', 'writerRequest', 'writerRequestMany', 'writerFindingAnswer', 'writerFindingDismiss', 'writerSettingsSave',
    'writerSettingsExport', 'writerSettingsImport', 'writerInstructionReset', 'writerInstructionKeep',
    'measuringOpen', 'measuringClose', 'measuringWindowLoaded', 'measuringContinue', 'measuringBack',
    'measuringChoose', 'measuringType', 'measuringCount', 'measuringDone', 'measuringFieldSet',
    'measuringItemTypeSet', 'tapeScan', 'tapeReconnect', 'tapeChoose', 'tapeForget', 'tapeDevPress',
    'dimensionGuideCountFieldSet', 'dimensionGuideSetCountFieldSet',
    'measuringStartOver', // MTC2: Start over
    'sessionSequenceBegin', // DS12: New session's sequence and "Dimensions to take"
    // NE8: the Look section's actions (master plan §4.8)
    'developAdjust', 'developBackToLook', 'developSetLook', 'developCopyTo', 'developSaveAsLook',
    'developSessionLayerSet', 'developInteractive',
    // NE10: the look writes and Match to reference (master plan §4.8)
    'lookCreate', 'lookRename', 'lookSave', 'lookDuplicate', 'lookRemove', 'lookSetReference', 'lookMatch', 'lookClearMatch',
    'setShotLook', 'setRuleShotLook', 'setAddedShotLook', // NE10: a template shot's look
    'sessionSourceSet', 'developNatively', // NE12: the source switches (MC-ND14 §2)
    'redevelop', 'readinessMarkLookApproved', // NE14: the person's actions
    'perspectiveSet', 'perspectiveClear', // NE16: the four-point perspective (MC-ND13 §7–§8)
    'chartMeasure', 'chartConfirm', // NE18: Calibrate from chart (MC-ND16 §A)
    'plateArm', 'plateArmCancel', 'studioSetName', 'studioSetActive', // SC1: Retake wide plate, Cancel, the sets
    'studioSetMethods', 'rollerKindCreate', 'rollerKindSave', 'rollerKindRemove', 'cleanupMarkRoller', 'cleanupUnmark', // SC3: methods, kinds, marks
    'studioSetEvenBackground', 'studioSetReferenceWhite', 'studioSetOutline', 'cleanupSetEvening', // SC5
    'setShotCleanup', 'setRuleShotCleanup', 'setAddedShotCleanup', // SC3: a template shot's clean-up
    'cleanupSetEnabled', // SC6: the photo's clean-up switch (a person's action)
    'rollerKindCalibrate', 'contactShadowCalibrate', 'referenceWhiteMeasure', // SC7: the studio's calibrations
  ],
  HELPER: [
    'unwrap', 'previewUrl', 'illustrationUrl', 'isRemote', 'withheldLine', 'waitsLine', 'confirmedText', 'shownOf', 'valuesOf', 'canCompose',
  ],
  EVENT: [
    'onGuideExampleChanged', 'onGuideDraftsChanged',
    'onWorkChanged', // MG2: `work_changed` (the `['work']` keys)
    'onWorkSearchReady', // MG6: `work_search_ready` (the asking dialog asks again)
    'onSessionsChanged', 'onSessionRev', 'onResearchChanged', 'onCameraStatus', 'onCaptureNotTaken', 'onPhoneOpenedSession', 'onFingerprintPending',
    'onWorkspaceEvents', 'onPhotoAdded', 'onFileDrop', 'onConversationsChanged', 'onLabelsChanged', 'onPictureReady', 'onBringBack',
    'onExportProgress', 'onHistoryChanged', 'onEditMenu', 'onIllustrationsChanged', 'onPublishProgress', 'onOpenAiReview', 'onSearchEvents',
    'onMeasuringChanged', 'onTapeChanged', 'onTapeCandidatesChanged',
    'onDevelopChanged', // NE5: `develop_changed` (`qk.develop(id)`)
    'onReadinessChanged', // NE14: `readiness_changed` (`qk.readiness()`)
    'onDevelopRendered', 'onLooksChanged', // NE8: `develop_rendered` (an interactive image), `looks_changed`
    'onIllustratorRedoChanged', // DS9: `illustrator_redo_changed` (`qk.illustratorRedo()`)
    'onStudioChanged', // SC1: `studio_changed` (`qk.studio()`)
  ],
};

/**
 * The window's files allowed to import a READ (or `commands`), each with why (QC8: every exception has its reason; an
 * entry whose import no longer exists fails the guard). `name` is the function, `commands`, or for a namespace import the
 * module (`services/<m>`).
 */
export const ALLOW: readonly Allowed[] = [
  { file: 'features/compose/ComposeMode.tsx', name: 'getTemplateView', reason: 'The incoming framing is read as the input of a framing save (QC7: a write never takes a kept answer).' },
  { file: 'features/workspace/illustrationsCache.ts', name: 'illustrationsList', reason: "The drawings key's own loader (IC4, DS1–DS3): one read per session in flight, the latest wins, its answer written to `qk.drawings(s)`; screens and the read-ahead read the drawings through it." },
];

const parse = (source: Source) => ts.createSourceFile(source.path, source.text, ts.ScriptTarget.Latest, true, source.path.endsWith('.tsx') ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
const isExported = (node: ts.Node) => (ts.canHaveModifiers(node) ? ts.getModifiers(node) ?? [] : []).some(m => m.kind === ts.SyntaxKind.ExportKeyword);

/** `services/<m>` for a `services/*.ts` path (not nested), else `null`. */
function serviceModule(path: string): string | null {
  const match = /^services\/([^/]+)\.ts$/.exec(path);
  return match ? `services/${match[1]}` : null;
}

/** The exported functions of one service file (function declarations and exported `const` arrow / function expressions). */
export function exportedFunctions(source: Source): string[] {
  const names: string[] = [];
  for (const statement of parse(source).statements) {
    if (!isExported(statement)) continue;
    if (ts.isFunctionDeclaration(statement) && statement.name) names.push(statement.name.text);
    if (ts.isVariableStatement(statement)) {
      for (const declaration of statement.declarationList.declarations) {
        const init = declaration.initializer;
        if (init && ts.isIdentifier(declaration.name) && (ts.isArrowFunction(init) || ts.isFunctionExpression(init))) names.push(declaration.name.text);
      }
    }
  }
  return names;
}

/** Every service export by module (`services/<m>` → its exported functions). */
export function serviceExports(sources: readonly Source[]): Map<string, string[]> {
  const result = new Map<string, string[]>();
  for (const source of sources) {
    const module = serviceModule(source.path);
    if (module) result.set(module, exportedFunctions(source));
  }
  return result;
}

/** QC8 C14: every export in exactly one class. Findings: `<name> unclassified`, `<name> twice`. */
export function classify(sources: readonly Source[], table: ClassTable = CLASSES): string[] {
  const findings: string[] = [];
  const classesOf = new Map<string, ReadClass[]>();
  (Object.keys(table) as ReadClass[]).forEach(kind => table[kind].forEach(name => classesOf.set(name, [...(classesOf.get(name) ?? []), kind])));
  for (const [name, kinds] of classesOf) if (kinds.length > 1) findings.push(`${name} twice (${kinds.join(', ')})`);
  for (const names of serviceExports(sources).values()) {
    for (const name of names) if (!classesOf.has(name)) findings.push(`${name} unclassified`);
  }
  return findings;
}

/** Whether `path` is a file of the window the guard watches (QC8: outside `lib/query/`, `services/`, `phone/`, `test/`, `__tests__/`). */
export function watched(path: string): boolean {
  if (!/\.(ts|tsx)$/.test(path) || path.endsWith('.d.ts')) return false;
  if (/^(lib\/query|services|phone|test)\//.test(path)) return false;
  return !/(^|\/)__tests__\//.test(path);
}

/** The path (relative to `src`, without extension) an import specifier names; `null` for a package. */
function importedPath(from: string, specifier: string): string | null {
  let target: string;
  if (specifier.startsWith('@/')) target = specifier.slice(2);
  else if (specifier.startsWith('.')) {
    const parts = from.split('/').slice(0, -1);
    for (const piece of specifier.split('/')) {
      if (piece === '.' || piece === '') continue;
      if (piece === '..') parts.pop();
      else parts.push(piece);
    }
    target = parts.join('/');
  } else return null;
  return target.replace(/\.(ts|tsx|js)$/, '');
}

/** The module an import specifier names, when it is a service (`@/services/x`, or a relative path into `src/services/`). */
function importedService(from: string, specifier: string): string | null {
  const target = importedPath(from, specifier);
  const match = target === null ? null : /^services\/([^/]+)$/.exec(target);
  return match ? `services/${match[1]}` : null;
}

/** CR31: the phone's API module (`phone/api`), when the specifier names it (`./api`, `../api`, `@/phone/api`). */
function importedPhoneApi(from: string, specifier: string): string | null {
  return importedPath(from, specifier) === PHONE_API ? PHONE_API : null;
}

type Imported = { file: string; name: string };

/** Every import of a READ function, of `commands` (`services/bindings`), or a namespace / `import()` of a module with a READ. */
function readImports(source: Source, readsOf: Map<string, Set<string>>, moduleOf: (from: string, specifier: string) => string | null = importedService): Imported[] {
  const found: Imported[] = [];
  const file = source.path;
  const whole = (module: string) => {
    if (module === 'services/bindings' || (readsOf.get(module)?.size ?? 0) > 0) found.push({ file, name: module });
  };
  const visit = (node: ts.Node) => {
    if (ts.isImportDeclaration(node) && ts.isStringLiteral(node.moduleSpecifier) && !node.importClause?.isTypeOnly) {
      const module = moduleOf(file, node.moduleSpecifier.text);
      const bindings = node.importClause?.namedBindings;
      if (module && bindings) {
        if (ts.isNamespaceImport(bindings)) whole(module);
        else {
          for (const element of bindings.elements) {
            if (element.isTypeOnly) continue;
            const name = (element.propertyName ?? element.name).text;
            if (readsOf.get(module)?.has(name) || (module === 'services/bindings' && name === 'commands')) found.push({ file, name });
          }
        }
      }
    }
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) {
      const [argument] = node.arguments;
      if (argument && ts.isStringLiteralLike(argument)) {
        const module = moduleOf(file, argument.text);
        if (module) whole(module);
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(parse(source));
  return found;
}

/**
 * QC8 C13: the window's reads around the client. Findings: `<file> <name>` for each import not in `allow`;
 * `ALLOW <file> <name>: no reason` and `ALLOW <file> <name>: no such import` for the allow-list's own faults.
 */
export function readsAround(sources: readonly Source[], table: ClassTable = CLASSES, allow: readonly Allowed[] = ALLOW): string[] {
  const read = new Set(table.READ);
  const readsOf = new Map<string, Set<string>>();
  for (const [module, names] of serviceExports(sources)) readsOf.set(module, new Set(names.filter(name => read.has(name))));
  const imports = sources.filter(source => watched(source.path)).flatMap(source => readImports(source, readsOf));
  const allowed = (entry: Imported) => allow.some(a => a.file === entry.file && a.name === entry.name);
  const findings = imports.filter(entry => !allowed(entry)).map(entry => `${entry.file} ${entry.name}`);
  for (const entry of allow) {
    if (entry.reason.trim() === '') findings.push(`ALLOW ${entry.file} ${entry.name}: no reason`);
    if (!imports.some(found => found.file === entry.file && found.name === entry.name)) findings.push(`ALLOW ${entry.file} ${entry.name}: no such import`);
  }
  return [...new Set(findings)];
}

// ---- CR31 (QC8, QC9): the phone's page and its own client ----

/** The phone's API module (`phone/api.ts`), as `importedPath` names it. */
export const PHONE_API = 'phone/api';

/**
 * QC8 (the phone, CR31): every exported function of `phone/api.ts`, in exactly one class. READ: a read of the Mac's data
 * the page keeps (through `phone/query.ts` only). ON_DEMAND: never kept (`hello` is the handshake, read at each socket
 * open; the shop's search is answered only to the asking box; a new item's SKU must be fresh each time, QC9 (g)).
 */
export const PHONE_CLASSES: ClassTable = {
  READ: ['session', 'sessionsPage', 'searchSessions', 'searchItems', // DS14: `sessionFields` went with the start step
    'measuring', 'tapeState', 'measuringProperties', // MT4: the run snapshot, the tape, the Properties page (keys in `phone/query.ts`)
    'measuringDrawings', // MTC3: the run's drawings, read once per run (`pk.measuringDrawings`)
  ],
  ON_DEMAND: [
    'hello', // the handshake (the Mac's start), asked again at each socket open
    'searchShop', // the shop's search, answered only to the asking box
    'newItem', // a new item's SKU must be fresh each time (two new items never share one)
    'proposeSku', // MGC5: a new item's SKU must be fresh each time
    'searchManager', 'managerImage', // MG8: Manager's hits and their images, answered only to the asking box (never kept)
  ],
  ACTION: [
    'capture', 'focus', 'focusClear', 'setCurrent', 'retake', 'movePhoto', 'classifyPhoto', 'deletePhoto', 'saveComposition',
    'resetComposition', 'exposureCompositionSave', 'exposureCompositionReset', 'openSession', 'leaveSession', 'finishSession',
    'startSession', // DS14: `setField` went with the start step (10I MC-MT15)
    'sessionSequence', // DS12: "Dimensions to take" from the phone
    // MT4: the measuring run's actions (each with its request id)
    'measuringOpen', 'measuringLeave', 'measuringContinue', 'measuringBack', 'measuringChoose', 'measuringType', 'measuringCount',
    'measuringDone', 'measuringField', 'measuringItemType', 'tapeReconnect',
    'measuringStartOver', // MTC3: Start over from the phone
    'plateArm', 'plateCancel', // SC1: Retake wide plate and Cancel from the phone
  ],
  HELPER: ['takeToken', 'forgetToken', 'coverUrl', 'previewUrl', 'exampleUrl', 'quickUrl', 'waitingUrl', 'socketUrl',
    'measuringViewDrawingUrl', // MTC3: a view drawing's file address (an image source, like `previewUrl`)
  ],
  EVENT: [],
};

/** The phone's files allowed to import a READ of `phone/api.ts` (none: every read is a query function of `phone/query.ts`). */
export const PHONE_ALLOW: readonly Allowed[] = [];

/** QC8 (the phone): every export of `phone/api.ts` in exactly one class. Findings as `classify`'s. */
export function classifyPhone(sources: readonly Source[], table: ClassTable = PHONE_CLASSES): string[] {
  const api = sources.find(source => source.path === `${PHONE_API}.ts`);
  const findings: string[] = [];
  const classesOf = new Map<string, ReadClass[]>();
  (Object.keys(table) as ReadClass[]).forEach(kind => table[kind].forEach(name => classesOf.set(name, [...(classesOf.get(name) ?? []), kind])));
  for (const [name, kinds] of classesOf) if (kinds.length > 1) findings.push(`${name} twice (${kinds.join(', ')})`);
  for (const name of api ? exportedFunctions(api) : []) if (!classesOf.has(name)) findings.push(`${name} unclassified`);
  return findings;
}

/** Whether `path` is a file of the phone's page the guard watches (QC8: inside `phone/`, outside `phone/query.ts` and `__tests__/`). */
export function phoneWatched(path: string): boolean {
  if (!/\.(ts|tsx)$/.test(path) || path.endsWith('.d.ts')) return false;
  if (!path.startsWith('phone/') || path === 'phone/query.ts') return false;
  return !/(^|\/)__tests__\//.test(path);
}

/** QC8 (the phone, CR31·C7): the phone's reads around its client. Findings as `readsAround`'s (a namespace import: `phone/api`). */
export function phoneReadsAround(sources: readonly Source[], table: ClassTable = PHONE_CLASSES, allow: readonly Allowed[] = PHONE_ALLOW): string[] {
  const readsOf = new Map([[PHONE_API, new Set(table.READ)]]);
  const imports = sources.filter(source => phoneWatched(source.path)).flatMap(source => readImports(source, readsOf, importedPhoneApi));
  const allowed = (entry: Imported) => allow.some(a => a.file === entry.file && a.name === entry.name);
  const findings = imports.filter(entry => !allowed(entry)).map(entry => `${entry.file} ${entry.name}`);
  for (const entry of allow) {
    if (entry.reason.trim() === '') findings.push(`ALLOW ${entry.file} ${entry.name}: no reason`);
    if (!imports.some(found => found.file === entry.file && found.name === entry.name)) findings.push(`ALLOW ${entry.file} ${entry.name}: no such import`);
  }
  return [...new Set(findings)];
}
