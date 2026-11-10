import {test} from 'node:test';
import assert from 'node:assert/strict';
import {extractPaperProfile} from './profile.mjs';

function fixture() {
  return {trace:{executions:[{sequence_number:'7',instructions:'13',instruction_profile:{
    version:1,truncated:false,page_details_truncated:false,stack_details_truncated:false,
    blocks:[{instructions:'5'}],dynamic_charges:[{category:'bulk_length',instructions:'2'},{category:'stable_api',instructions:'1'}],
    api_calls:[{api:'msg_reply',base_instructions:'2',byte_instructions:'1',direct_instructions:'0'}],
    page_charges:[{memory:'heap',instructions:'2'}],rules:[{instructions:'13'}],stacks:[],stack_charges:[],limitations:[],
    ledger:{static_instructions:'5',dynamic_instructions:'2',api_instructions:'3',stable_api_instructions:'1',heap_page_instructions:'2',stable_page_instructions:'0',other_known_instructions:'0',raw_instructions:'13',reported_instructions:'13',adjustment:'0',unexplained_instructions:'0',reconciled:true}
  }}]}};
}
test('complete instruction ledger retains explicitly complete bounded stack attribution',()=>{
  const result=extractPaperProfile(fixture());assert.equal(result.instructions,'13');assert.equal(result.stackAttribution,'complete');assert.equal(result.stackDetailsTruncated,false);assert.equal(result.blocks.length,1);
});
test('bounded partial stack attribution preserves complete block/API/page ledger',()=>{
  const input=fixture();input.trace.executions[0].instruction_profile.stack_details_truncated=true;
  const result=extractPaperProfile(input);assert.equal(result.stackAttribution,'partial');assert.equal(result.stackDetailsTruncated,true);assert.equal(result.ledger.reconciled,true);assert.equal(result.apiCalls.length,1);assert.equal(result.pageDetailsTruncated,false);
});
test('missing or inconsistent instruction and page evidence cannot qualify',()=>{
  const mutations=[
    p=>delete p.ledger,p=>{p.truncated=true},p=>{p.page_details_truncated=true},p=>delete p.stack_details_truncated,
    p=>{p.ledger.reconciled=false},p=>{p.ledger.reported_instructions='14'},p=>{p.ledger.unexplained_instructions='1'},
    p=>delete p.ledger.raw_instructions,p=>{p.ledger.dynamic_instructions='3'},p=>{p.blocks[0].instructions='4'},
    p=>delete p.blocks,p=>{p.api_calls[0].base_instructions='1'},p=>{p.page_charges=[]},p=>{p.rules=[]}
  ];
  for(const mutate of mutations){const input=fixture();mutate(input.trace.executions[0].instruction_profile);assert.throws(()=>extractPaperProfile(input));}
  const missing=fixture();missing.trace.executions=[];assert.throws(()=>extractPaperProfile(missing));
});
