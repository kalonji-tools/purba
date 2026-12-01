// fake API: saves each /v1/messages body; first main request gets an Agent call, all else "OK"
import http from 'node:http'; import fs from 'node:fs';
let n=0, sent=false; const out=process.argv[2];
http.createServer((q,r)=>{let b='';q.on('data',d=>b+=d);q.on('end',()=>{
 if(!(q.method==='POST'&&q.url.startsWith('/v1/messages')&&!q.url.includes('count_tokens'))){fs.appendFileSync(out+'/other.log',q.method+' '+q.url+'\n');r.writeHead(q.url.includes('count_tokens')?200:404,{'content-type':'application/json'});r.end(q.url.includes('count_tokens')?'{"input_tokens":1000}':'{}');return}
 const j=JSON.parse(b);fs.writeFileSync(`${out}/req-${String(++n).padStart(2,'0')}.json`,b);
 const ag=(j.tools||[]).some(t=>t.name==='Agent');const call=ag&&!sent;if(call)sent=true;
 const ev=(t,d)=>r.write(`event: ${t}\ndata: ${JSON.stringify({type:t,...d})}\n\n`);
 const block=call?{type:'tool_use',id:'toolu_fake1',name:'Agent',input:{}}:{type:'text',text:''};
 if(!j.stream){r.writeHead(200,{'content-type':'application/json'});r.end(JSON.stringify({id:'msg_'+n,type:'message',role:'assistant',model:j.model,content:[{type:'text',text:'OK'}],stop_reason:'end_turn',stop_sequence:null,usage:{input_tokens:1,output_tokens:1}}));return}
 r.writeHead(200,{'content-type':'text/event-stream'});
 ev('message_start',{message:{id:'msg_'+n,type:'message',role:'assistant',model:j.model,content:[],stop_reason:null,stop_sequence:null,usage:{input_tokens:1,output_tokens:1}}});
 ev('content_block_start',{index:0,content_block:block});
 ev('content_block_delta',{index:0,delta:call?{type:'input_json_delta',partial_json:JSON.stringify({description:'probe',prompt:'Reply OK. Use no tools.',subagent_type:'general-purpose',run_in_background:false})}:{type:'text_delta',text:'OK'}});
 ev('content_block_stop',{index:0});
 ev('message_delta',{delta:{stop_reason:call?'tool_use':'end_turn',stop_sequence:null},usage:{output_tokens:1}});ev('message_stop',{});r.end();
})}).listen(8123,'127.0.0.1');
