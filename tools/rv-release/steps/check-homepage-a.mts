import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {parse, defaultTreeAdapter} from 'parse5';
import type {DefaultTreeAdapterMap} from 'parse5';

type Node = DefaultTreeAdapterMap['node'];
type Element = DefaultTreeAdapterMap['element'];

const [html,manifest]=process.argv.slice(2);
const bytes=readFileSync(html);
const expected=(JSON.parse(readFileSync(manifest,'utf8')) as {outputs?: Record<string,{sha256?: string}>}).outputs?.['checkout:dist/web/index.html']?.sha256;
if(createHash('sha256').update(bytes).digest('hex')!==expected)throw Error('Staged homepage differs from its reviewed build manifest.');

const attr=(node: Node,name: string)=> ('attrs' in node ? node.attrs : undefined)?.find(a=>a.name===name)?.value??'';
const hasClass=(node: Node,name: string)=>attr(node,'class').split(/\s+/).includes(name);
const children=(node: Node | undefined) => (node && "childNodes" in node ? node.childNodes : []).filter(defaultTreeAdapter.isElementNode);
function elements(node: Node): Element[]{
  return [...(defaultTreeAdapter.isElementNode(node) ? [node] : []),...children(node).flatMap(elements)];
}
function text(node: Node): string {return defaultTreeAdapter.isTextNode(node)?node.value:('childNodes' in node ? node.childNodes : []).map(text).join('');}
function one(nodes: Element[],predicate: (node: Element) => boolean,label: string){
  const matches=nodes.filter(predicate);
  if(matches.length!==1)throw Error('Expected one '+label+' in the staged variant-A homepage.');
  return matches[0];
}
function exact(node: Element | undefined,words: string){
  if(!node||text(node).replace(/\s+/g,' ').trim()!==words)throw Error('Variant-A homepage must say “'+words+'”.');
}

const all=elements(parse(bytes.toString('utf8')));
const box=one(all,n=>hasClass(n,'explain'),'explainer'), parts=children(box);
const problem=one(all,n=>attr(n,'id')==='problem','problem section');
const items=children(problem);
const heading=one(items,n=>n.tagName==='h2'&&attr(n,'id')==='h-problem','problem heading');
const proof=one(items,n=>n.tagName==='div'&&hasClass(n,'proof'),'proof cards');
const statement=one(items,n=>n.tagName==='p'&&hasClass(n,'statement'),'statement');
exact(statement,"There's a better way: RichView.");
if(items.indexOf(proof)!==items.indexOf(heading)+1 || items.indexOf(statement)<=items.indexOf(proof) || items.indexOf(box)<=items.indexOf(statement))throw Error('Expected the problem heading, proof cards, statement and explainer in that order.');
exact(one(parts,n=>attr(n,'id')==='h-what','heading'),'How does RichView work?');
exact(one(parts,n=>n.tagName==='p'&&hasClass(n,'explain__lead'),'lead sentence'),'RichView is a CLI that works entirely offline to turn a text specification into a beautiful, interactive HTML file with charts, images and more.');
const ecosystem=one(parts,n=>n.tagName==='p'&&hasClass(n,'explain__ecosystem'),'ecosystem sentence');
exact(ecosystem,'The broader ecosystem adds publishing, a VS Code extension, slides, brand styles and backgrounds.');
const flow=one(parts,n=>n.tagName==='ol'&&hasClass(n,'eco--workflow'),'workflow');
exact(children(children(flow)[0]).find(n=>n.tagName==='h4'),'Write a specification');
// Daniel approved this homepage with his go of 28 Nov 2026 (the release packet's homepage crops): the ecosystem cards'
// headings are links to their guides, Slides among them. That one link, the heading of an ecosystem card, is the only slide link
// the homepage may carry; the old slide block, deck links, slide images, any other slides-guide link and links in the
// ecosystem sentence still fail. The card may show one decorative slide picture in its own visual.
const slidesCardHeading=(n: Element)=>{
  const h3=n.parentNode as Element|null, card=h3?.parentNode as Element|null;
  return attr(n,'href')==='/docs/slides'&&h3?.tagName==='h3'&&children(h3).length===1&&!!card&&card.tagName==='li'&&hasClass(card,'eco__card');
};
const slidesCards=all.filter(n=>n.tagName==='a'&&slidesCardHeading(n)).map(n=>(n.parentNode as Element).parentNode as Element);
if(slidesCards.length>1)throw Error('Homepage contains more than one Slides ecosystem card.');
// The Slides card's own picture: one decorative image in that card's visual, nowhere else.
const slidesCardImage=(n: Element)=>{
  const visual=n.parentNode as Element|null;
  return hasClass(n,'eco__slide')&&attr(n,'alt')===''&&!!visual&&hasClass(visual,'eco__visual')&&attr(visual,'aria-hidden')==='true'&&slidesCards.includes(visual.parentNode as Element);
};
if(elements(ecosystem).some(n=>n.tagName==='a')||all.some(n=>
  attr(n,'id')==='h-home-slides'||hasClass(n,'home-slides')||
  (n.tagName==='a'&&(/\/monthly-review\//.test(attr(n,'href'))||(attr(n,'href').startsWith('/docs/slides')&&!slidesCardHeading(n))))||
  (n.tagName==='img'&&attr(n,'src').startsWith('/landing/slides/')&&!slidesCardImage(n))
))throw Error('Homepage contains a slide link or block.');
