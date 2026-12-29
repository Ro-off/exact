const $drawings=new Map();
function $paintSymbol(node,source){
  if(node._symbol===source&&node.firstChild)return;
  if(node._symbol!==undefined||!node.firstChild||node.innerHTML!==source){
    let drawing=$drawings.get(source);
    if(drawing)node.replaceChildren(drawing.cloneNode(true));
    else{
      node.innerHTML=source;
      if(!source.startsWith('<image')){
        drawing=document.createDocumentFragment();
        for(const child of node.childNodes)drawing.append(child.cloneNode(true));
        $drawings.set(source,drawing);
      }
    }
  }
  node._symbol=source;
}
