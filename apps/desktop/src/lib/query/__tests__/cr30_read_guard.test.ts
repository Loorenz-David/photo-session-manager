/**
 * CR30·U4 — the read guard (`plans/CR30_window_reads_one_client.md` rows CR30·C13, C14; `master_plan_corrections.md`
 * §5 QC8; book 11 rule 7 "a check in the test suite refuses a screen that reads the app's data around the client",
 * rule 15 "a guard ships with proof that it can fail"). `readsAround` / `classify` over the repository's own `src` (read
 * with `fs`; Vitest runs from `apps/desktop`) and over planted `{ path, text }` sources.
 */
import { describe, expect, it } from 'vitest';
// @ts-expect-error The frontend tsconfig omits Node types; Vitest runs this test in Node.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { ALLOW, CLASSES, classify, readsAround, type ClassTable, type Source } from '../readGuard';

/** Every `.ts` / `.tsx` file under `src`, with its path relative to `src`. */
function repository(): Source[] {
  const sources: Source[] = [];
  const walk = (dir: string) => {
    for (const name of readdirSync(dir) as string[]) {
      const path = `${dir}/${name}`;
      if (statSync(path).isDirectory()) walk(path);
      else if (/\.(ts|tsx)$/.test(name)) sources.push({ path: path.slice('src/'.length), text: readFileSync(path, 'utf8') as string });
    }
  };
  walk('src');
  return sources;
}

const REPO = repository();
const planted = (path: string, text: string): Source[] => [...REPO, { path, text }];

describe('CR30·C13 reads around the client', () => {
  it('cr30_c13a_the_window_as_built_reads_only_through_the_client', () => {
    expect(REPO.some(source => source.path === 'services/attributes.ts')).toBe(true);
    expect(REPO.filter(source => source.path.startsWith('features/')).length).toBeGreaterThan(100);
    expect(readsAround(REPO)).toEqual([]);
  });

  it('cr30_c13b_a_planted_read_is_found', () => {
    expect(readsAround(planted('features/x/Y.tsx', "import { getForm } from '@/services/attributes';\n"))).toEqual(['features/x/Y.tsx getForm']);
  });

  it('cr30_c13c_an_aliased_read_is_found_by_its_name', () => {
    expect(readsAround(planted('features/x/Y.tsx', "import { getForm as read } from '@/services/attributes';\n"))).toEqual(['features/x/Y.tsx getForm']);
  });

  it('cr30_c13d_a_namespace_import_is_found_by_its_module', () => {
    expect(readsAround(planted('features/x/Y.tsx', "import * as a from '../../services/attributes';\n"))).toEqual(['features/x/Y.tsx services/attributes']);
  });

  it('cr30_c13e_the_raw_commands_are_found', () => {
    expect(readsAround(planted('features/x/Y.tsx', "import { commands } from '@/services/bindings';\n"))).toEqual(['features/x/Y.tsx commands']);
  });

  it('cr30_c13f_the_allow_list_needs_a_reason_and_a_live_import', () => {
    const allow = [
      ...ALLOW,
      { file: 'features/x/Y.tsx', name: 'getForm', reason: '' },
      { file: 'features/x/Gone.tsx', name: 'getForm', reason: 'It once read the form here.' },
    ];
    expect(readsAround(planted('features/x/Y.tsx', "import { getForm } from '@/services/attributes';\n"), CLASSES, allow)).toEqual([
      'ALLOW features/x/Y.tsx getForm: no reason',
      'ALLOW features/x/Gone.tsx getForm: no such import',
    ]);
  });

  it('cr30_c13_a_dynamic_import_and_a_type_import', () => {
    // An `import()` of a module with a READ counts as a namespace; a type-only import reads nothing.
    expect(readsAround(planted('features/x/Y.tsx', "const m = import('@/services/attributes');\nimport type { Form } from '@/services/attributes';\n")))
      .toEqual(['features/x/Y.tsx services/attributes']);
  });
});

describe('CR30·C14 every service export classified once', () => {
  it('cr30_c14a_every_export_is_in_exactly_one_class', () => {
    expect(classify(REPO)).toEqual([]);
  });

  it('cr30_c14b_a_new_service_read_is_unclassified', () => {
    expect(classify(planted('services/z.ts', 'export async function zGet() {}\n'))).toEqual(['zGet unclassified']);
  });

  it('cr30_c14c_a_function_in_two_classes_is_found', () => {
    const table: ClassTable = { ...CLASSES, ACTION: [...CLASSES.ACTION, 'getForm'] };
    expect(classify(REPO, table)).toEqual(['getForm twice (READ, ACTION)']);
  });
});
