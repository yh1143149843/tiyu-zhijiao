import { createApp } from "vue";
import { createPinia } from "pinia";
import App from "./App.vue";
import router from "./router";

createApp(App).use(createPinia()).use(router).mount("#app");

// Delegate press feedback to include teleported dialogs and dynamic tools.
const control='button, a[href], input[type=button], input[type=submit], [role=button], [role=menuitem], [role=tab], .n-menu-item-content, .n-base-selection, .n-checkbox, .n-radio, .n-switch, .n-tabs-tab, .n-base-select-option';
const presses=new Map<string,{el:HTMLElement,animation:Animation}>();
function release(id:string){
  const item=presses.get(id);
  if(!item)return;
  presses.delete(id);
  const from=getComputedStyle(item.el).scale;
  item.animation.cancel();
  item.el.animate([{scale:from==="none"?"0.97":from},{scale:"1.025",offset:.55},{scale:"1"}],{duration:230,easing:"ease-out"});
}
function press(target:EventTarget|null,id:string){
  if(!(target instanceof Element)||matchMedia("(prefers-reduced-motion: reduce)").matches||presses.has(id))return;
  let el=target.closest<HTMLElement>(control);
  if(!el||el.closest(':disabled,[aria-disabled=true],.n-button--disabled,[inert]'))return;
  if(el.classList.contains("edit-hit"))el=el.closest("td,th")||el;
  const animation=el.animate([{scale:"1"},{scale:el.offsetWidth>150?"0.976":"0.93"}],{duration:95,easing:"ease-out",fill:"forwards"});
  presses.set(id,{el,animation});
}
window.addEventListener("pointerdown",e=>{if(e.button===0)press(e.target,String(e.pointerId))},true);
for(const type of ["pointerup","pointercancel"] as const)window.addEventListener(type,e=>release(String(e.pointerId)),true);
window.addEventListener("keydown",e=>{if(!e.repeat&&(e.key==="Enter"||e.key===" "))press(e.target,e.key)},true);
window.addEventListener("keyup",e=>release(e.key),true);
window.addEventListener("blur",()=>[...presses.keys()].forEach(release));
