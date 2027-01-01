// Add purchase evidence to the selected survey without changing Life's intended routes.
let links=el('accounts');
if(!links){
 links=document.createElement('div');
 links.id='accounts';
 el('changes').after(links);
}
links.replaceChildren();
const buyers=rows('q'), shops=rows('g');
const cents=v=>BigInt(v).toLocaleString('en-US')+'¢';
const signed=v=>(BigInt(v)>0n?'+':'')+cents(v);
const link=(id,label)=>{
 const button=document.createElement('button');
 button.textContent=label;
 button.onclick=()=>{el('find').value=id;paint()};
 links.append(button);
};
if(mode==='purchases'){
 const paid=buyers.filter(([,b])=>b[0]).length;
 const short=buyers.filter(([,b])=>b[1]==='unaffordable').length;
 el('legend').textContent='Teal bought '+paid+' · coral unaffordable '+short+' · gray no access '+(buyers.length-paid-short)+' · totals include unmapped homes';
 for(const [id,[shop,reason]] of buyers){
  const building=data['h/'+id][0];
  dot(data['b/'+building]?.[0],2,shop?blue:reason==='unaffordable'?red:'#849398');
 }
}
if(mode==='results'){
 el('legend').textContent='Teal covers costs · coral operating loss · size by baskets sold';
 for(const [id,[result,,n]] of shops){
  dot(data['j/'+id][0],n+1,BigInt(result)<0n?red:blue);
  link(id,data['j/'+id][2]+' '+signed(result));
 }
}
const target=selected?.[0]||query;
const group=data['p/'+target]?.[2]||target;
const budget=data['q/'+group];
if(budget){
 const [shop,reason,available,spent,shortfall,walk]=budget;
 const [home,preferred]=data['h/'+group];
 if(group===target)info=group+' · preferred '+(preferred||'none');
 info+=' · budget '+cents(available)+' · '+reason.replaceAll('_',' ');
 if(shop){
  info+=' · spent '+cents(spent)+' · '+walk+' s walk';
  link(shop,'Bought at '+data['j/'+shop][2]);
  dot(data['j/'+shop][0],8,blue);
 }
 if(shortfall)info+=' · short by '+cents(shortfall);
 dot(data['b/'+home]?.[0],8,red);
}
for(const [id,[result,sales,n]] of shops){
 if(id!==target && data['j/'+id][3]!==target)continue;
 info+=' · '+n+' baskets · sales '+cents(sales)+' · operating result '+signed(result);
 for(const [key,[store]] of buyers)if(store===id)link(key,key);
}
for(const [id] of groups(target))link(id,id);
