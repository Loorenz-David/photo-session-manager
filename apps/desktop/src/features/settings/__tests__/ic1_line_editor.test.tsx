import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { DimensionGuide } from '@/services/dimensionGuide';
import { chooseValue } from '@/test/select';
vi.mock('@/services/dimensionGuide', () => ({ dimensionGuideLineAdd: vi.fn(), dimensionGuideLineSet: vi.fn(), dimensionGuideLineRemove: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationReferenceRender: vi.fn(), illustrationUrl: (path:string)=>path }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path:string)=>path }));
import { dimensionGuideLineAdd, dimensionGuideLineSet } from '@/services/dimensionGuide';
import { DimensionLineEditor } from '../DimensionLineEditor';
import { useState } from 'react';

const width = { id:1, attribute_key:'custom.width', label:'Width',hint:null,required:true,field_missing:false };
const height = { id:2, attribute_key:'custom.height', label:'Height',hint:null,required:true,field_missing:false };
const view = { id:10,name:'Front',container_id:null,detail_of:null };
const widthLine={id:101,view_id:10,dimension_id:1,spec:JSON.stringify({rule:'extent',side:'bottom',row:0,direction:'straight',flip:false})};
const heightLine={id:102,view_id:10,dimension_id:2,spec:JSON.stringify({rule:'extent',side:'right',row:0,direction:'straight',flip:false})};
const guide=(withHeight=false): DimensionGuide => ({item_type:'Sideboards',dimensions:[width,height],views:[view],lines:withHeight?[widthLine,heightLine]:[widthLine],references:[]});
const show=(g:DimensionGuide,onSaved=vi.fn())=>render(<DimensionLineEditor guide={g} view={view} shot={null} examplePath={null} hasReference={false} nameOf={id=>id===1?'Width':'Height'} onSaved={onSaved}/>);
afterEach(()=>{cleanup();vi.clearAllMocks();});
it('ic1_c9a_add_line_calls_add_and_selects_returned_line',async()=>{
  const saved=guide(true);vi.mocked(dimensionGuideLineAdd).mockResolvedValue(saved);
  function Wrapper(){const [g,setGuide]=useState(guide());return <DimensionLineEditor guide={g} view={view} shot={null} examplePath={null} hasReference={false} nameOf={id=>id===1?'Width':'Height'} onSaved={setGuide}/>;}
  render(<Wrapper/>);
  await chooseValue(screen.getByRole('combobox',{name:'Add line'}),'2');
  await waitFor(()=>expect(dimensionGuideLineAdd).toHaveBeenCalledOnce());
  expect(dimensionGuideLineAdd).toHaveBeenCalledWith(10,2);
  expect(dimensionGuideLineSet).not.toHaveBeenCalled();
  await waitFor(()=>expect(screen.getByTestId('guide-line-102')).toHaveAttribute('data-selected','true'));
});
it('ic1_c9b_taken_side_and_row_shows_refusal_without_moving_line',async()=>{
  vi.mocked(dimensionGuideLineSet).mockRejectedValue({code:'line_place_taken',data:{side:'bottom',row:'0',line_id:'101'},message:'taken'});
  show(guide(true));
  fireEvent.click(within(screen.getByTestId('guide-line-102')).getByRole('button',{name:/^Height Outer edges/}));
  fireEvent.click(within(screen.getByRole('group',{name:'Side'})).getByRole('button',{name:'Bottom'}));
  const alert=await screen.findByRole('alert');
  expect(alert).toHaveTextContent('Bottom row 1 already has a line');
  expect(within(alert.parentElement!).getByRole('group',{name:'Side'})).toBeInTheDocument();
  expect(screen.getByTestId('guide-line-102')).toHaveTextContent('right · row 1');
});
