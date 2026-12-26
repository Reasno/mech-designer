const api=window.parent===window?await import("./sdk/index.js"):await import("/sdk/input/1.js").catch(()=>import("./sdk/index.js"));
const canvas=document.querySelector("canvas");const input=api.guest({target:canvas});
const suspend=()=>{globalThis.mechBlurred=true};if(input.hosted){window.addEventListener("message",e=>{if(e.source===parent&&e.data?.protocol===api.PROTOCOL&&e.data.state?.active===false)suspend()})}else{window.addEventListener("blur",suspend)}
document.addEventListener("visibilitychange",()=>{if(document.hidden)suspend()});await input.ready;if(!input.hosted)canvas.focus();const s=document.createElement("script");s.src="./game.js";document.body.append(s);
