const $drawings=new Map();
function $paintSymbol(node,source){
  if(node._symbol===source&&node.firstChild)return;
  if(node._symbol!==undefined||!node.firstChild||node.innerHTML!==source){
    let drawing=$drawings.get(source);
    /*template{*/if(source.startsWith('<image')){
      if(drawing&&node._symbol?.startsWith('<image')&&node.firstChild){
        node.firstChild.setAttribute('href',$href(drawing));
      }else{
        node.innerHTML=source;
        if(!drawing)$drawings.set(source,node.firstChild.getAttribute('href'));
      }
    }else /*}else{*//*}template*/if(drawing)node.replaceChildren(drawing.cloneNode(true));
    else{
      node.innerHTML=source;
      drawing=document.createDocumentFragment();
      for(const child of node.childNodes)drawing.append(child.cloneNode(true));
      $drawings.set(source,drawing);
    }
  }
  node._symbol=source;
}
