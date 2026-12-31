addToLibrary({mech_active(){if(globalThis.mechBlurred){globalThis.mechBlurred=false;return 0}return globalThis.gizletInput?.active()?1:0},mech_dimension(axis){const c=document.querySelector("canvas");const d=window.devicePixelRatio||1;return Math.max(1,Math.round((axis?c.clientHeight:c.clientWidth)*d))},mech_load__deps:["$stringToNewUTF8"],mech_load(n){const s=globalThis.gizletInput.storage.getItem("mech.designer"+(n?".bak":""));return s?stringToNewUTF8(s):0},mech_free__deps:["free"],mech_free(p){_free(p)},mech_save__deps:["$UTF8ToString"],mech_save(p,keep){try{const db=globalThis.gizletInput.storage,k="mech.designer",s=UTF8ToString(p),old=db.getItem(k);if(keep&&old)db.setItem(k+".bak",old);db.setItem(k,s);return db.getItem(k)===s?1:0}catch{return 0}},mech_observe__deps:["$UTF8ToString"],mech_observe(p){if(new URLSearchParams(location.search).has("playtest"))globalThis.mechState=JSON.parse(UTF8ToString(p))}});
addToLibrary({
  $mechAudio: {ctx:null, buffers:[], voices:[]},
  mech_sound_load__deps: ['$mechAudio','$UTF8ToString','$FS'],
  mech_sound_load(id, path) {
    const a = mechAudio;
    if (!a.ctx) {
      a.ctx = new AudioContext();
      const resume = () => { if (a.ctx.state === 'suspended') a.ctx.resume().catch(()=>{}); };
      window.addEventListener('pointerdown', resume);
      window.addEventListener('keydown', resume);
    }
    const bytes = FS.readFile(UTF8ToString(path));
    a.ctx.decodeAudioData(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset+bytes.byteLength))
      .then(buffer=>{a.buffers[id]=buffer;}).catch(e=>console.error('Sound decode failed', id, e));
  },
  mech_sound_play__deps: ['$mechAudio'],
  mech_sound_play(id, volume, pan, pitch) {
    const a=mechAudio, ctx=a.ctx, buffer=a.buffers[id];
    if (!buffer || !ctx) return;
    if (ctx.state === 'suspended') ctx.resume().catch(()=>{});
    if (a.voices[id]) a.voices[id].stop();
    const voice=ctx.createBufferSource(), gain=ctx.createGain(), stereo=ctx.createStereoPanner();
    gain.gain.value=0.55*volume; stereo.pan.value=pan; voice.playbackRate.value=pitch;
    voice.buffer=buffer; voice.connect(gain).connect(stereo).connect(ctx.destination);
    a.voices[id]=voice;
    voice.onended=()=>{if (a.voices[id]===voice) a.voices[id]=null;voice.disconnect();gain.disconnect();stereo.disconnect();};
    voice.start();
  },
});
