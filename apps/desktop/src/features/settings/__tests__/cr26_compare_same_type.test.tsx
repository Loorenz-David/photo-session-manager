import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { ComparePicker } from '../ComparePicker';
import { getTemplate, listTemplates, type Template } from '@/services/templates';
import { templateRulesList, type Rule } from '@/services/templateRules';

vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('../TemplateExample', () => ({ TemplateExample: () => null }));
const container = (id: number, name: string, final_no: number) => ({ id, name, final_no, shoot_no: final_no, description:null, example_file:null, example_path:null, presets:{split:false,shape:null,zoom:0,frame_position:{x:50,y:50}} });
const a=container(11,'Front',1), b=container(12,'Side',2), c=container(13,'Detail',3), d=container(14,'Wide',4);
const sideboards:Template={id:2,item_type:'Sideboards',containers:[a,b,c]};
const armchairs:Template={id:1,item_type:'Armchairs',containers:[container(21,'Front',1)]};
const shot=(container: typeof a, final_index:number) => ({container,mark:'template' as const,final_index,shoot_index:final_index,own_example:false,own_name:null,own_description:null});
const wide:Rule={id:30,position:1,name:'Wide',display_name:'Wide',sentence:'Wide',usable:true,own_final:false,own_shooting:false,conditions:[],shots:[shot(a,1),shot(b,2),shot(d,3)]};
const dialog=()=>screen.getByRole('dialog',{name:'Compare with another shot'});
beforeEach(()=>{
  vi.mocked(listTemplates).mockResolvedValue([{id:1,item_type:'Armchairs',container_count:1},{id:2,item_type:'Sideboards',container_count:3}]);
  vi.mocked(getTemplate).mockImplementation(async type=>type==='Sideboards'?sideboards:armchairs);
  vi.mocked(templateRulesList).mockResolvedValue([wide]);
});
afterEach(()=>{cleanup();vi.clearAllMocks();});
function open() { render(<ComparePicker open itemType="Sideboards" ruleId={null} containerId={12} onOpenChange={()=>undefined} onChoose={()=>undefined} />); }
it('cr26_c8a_own_item_type_is_first_with_the_amended_description',async()=>{
  open();
  await within(dialog()).findByRole('button',{name:'Sideboards'});
  expect(within(dialog()).getByText('Show another shot beside this one, of this item type or another. It changes neither template.')).toBeInTheDocument();
  expect(within(dialog()).getAllByRole('button').filter(button=>['Sideboards','Armchairs'].includes(button.textContent??'')).map(button=>button.textContent)).toEqual(['Sideboards','Armchairs']);
});
it('cr26_c8b_own_shot_is_omitted_only_in_its_own_set',async()=>{
  open(); fireEvent.click(await within(dialog()).findByRole('button',{name:'Sideboards'}));
  fireEvent.click(await within(dialog()).findByRole('button',{name:'Original'}));
  expect(within(dialog()).getAllByRole('button',{name:/ · /}).map(button=>button.getAttribute('aria-label'))).toEqual(['1 · Front','3 · Detail']);
  fireEvent.click(within(dialog()).getByRole('button',{name:'Back'}));
  fireEvent.click(within(dialog()).getByRole('button',{name:'Wide'}));
  expect(within(dialog()).getAllByRole('button',{name:/ · /}).map(button=>button.getAttribute('aria-label'))).toEqual(['1 · Front','2 · Side','4 · Wide']);
});
