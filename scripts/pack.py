"""Package and verify the runtime assets and both Gizlet targets."""
from pathlib import Path,PurePosixPath
import hashlib,json,os,re,shutil,stat,struct,sys,tempfile,tomllib,zipfile,subprocess,unicodedata
R=Path(__file__).resolve().parents[1];cache=Path(os.getenv('MECH_CACHE','/tmp/mech-designer-build'));dist=R/'dist';spec=tomllib.loads((R/'gizlet.toml').read_text());asset=spec['assets'][0]
dist=Path(os.getenv('MECH_DIST',dist))
if requested:=os.getenv('MECH_BUILD_VERSION'):
    if requested!=spec['version'] and not re.fullmatch(re.escape(spec['version'])+r'-dev\.[1-9][0-9]*',requested):
        raise ValueError('Build version must match the project version or its development channel')
    spec['version']=requested
def js(obj):return (json.dumps(obj,ensure_ascii=False,sort_keys=True,separators=(',',':'))+'\n').encode()
def sha(b):return hashlib.sha256(b).hexdigest()
def sums(f):return ''.join(f'{sha(v)}  {k}\n' for k,v in sorted(f.items())).encode()
def resources():
    files={p.relative_to(R/'assets').as_posix():p.read_bytes() for folder in ('models','textures','fonts','audio','ime') for p in (R/'assets'/folder).glob('*') if p.is_file()}
    for authoring in ('mechs','atelier-night','cutting-mat','paper-harbor','orbital-stand'):
        files.pop('textures/'+authoring+'.png',None)
    files['files.json']=js(sorted(files));return files
def stage(path):
    for k,v in resources().items():
        p=path/'assets'/k;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(v)
local=re.compile(rb'/(?:Users/[^/\0\s]+/|(?:private/)?tmp/(?:mech-|savanna-|crab-game)|(?:private/)?var/folders/)')
secret=re.compile(rb'-----BEGIN [^\n]*PRIVATE KEY-----|gh[pousr]_[a-zA-Z0-9_]{20,}|gzk_[a-zA-Z0-9_-]{20,}')
def verify(path):
    with zipfile.ZipFile(path) as z:
        names=z.namelist();seen=set()
        for name in names:
            key=unicodedata.normalize('NFC',name).casefold()
            if key in seen:raise ValueError('Duplicate extraction path: '+name)
            seen.add(key)
        assert all(not PurePosixPath(n).is_absolute() and '..' not in PurePosixPath(n).parts and '\\' not in n for n in names)
        f={n:z.read(n) for n in names};assert f.pop('CHECKSUMS')==sums(f)
        for n,v in f.items():
            if local.search(v) or secret.search(v):raise ValueError('Host path or credential match: '+n)
        if path.suffix=='.gzla':
            assert json.loads(f.pop('asset.json'))=={'schema':1,'id':spec['id'],**asset} and f==resources()
        else:
            m=json.loads(f['manifest.json']);a=m['assets'][0];p=path.parent/(spec['id']+'-assets-game.gzla');assert a['sha256']==sha(p.read_bytes()) and a['size']==p.stat().st_size
            assert m['version']==spec['version'] and m['id']==spec['id'];body=f[m['entry']]
            if m['tier']=='lite':assert body[:6]==b'\x7fELF\x02\x01' and struct.unpack_from('<H',body,18)[0]==183 and b'libraylib.so.600' in body
            else:assert f['mech_designer.wasm'][:8]==b'\0asm\x01\0\0\0' and b'canvas' in body
def archive(path,files,exe=''):
    files=dict(files);files['CHECKSUMS']=sums(files)
    with zipfile.ZipFile(path,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=7) as z:
        for n,v in sorted(files.items()):
            i=zipfile.ZipInfo(n,(2024,1,1,0,0,0));i.create_system=3;i.external_attr=(stat.S_IFREG|(0o755 if n==exe else 0o644))<<16;i.compress_type=zipfile.ZIP_DEFLATED;z.writestr(i,v)
    verify(path)
def notices():
    files={'licenses/ASSETS.md':(R/'ASSETS.md').read_bytes(),'licenses/mech-designer/LICENSE':(R/'LICENSE').read_bytes()}
    for mf in ['arm-meta.json','web-meta.json']:
        p=cache/mf
        if not p.is_file():continue
        for item in json.loads(p.read_text())['packages']:
            if item['name']=='mech-designer':continue
            src=Path(item['manifest_path']).parent
            if item['name']=='raylib-sys':
                files['licenses/raylib/LICENSE']=(src/'raylib/LICENSE').read_bytes()
            for q in sorted(src.glob('*')):
                if q.is_file() and re.match(r'^(LICENSE|COPYING|NOTICE)(?:[.-].*)?$',q.name,re.I):files['licenses/'+item['name']+'/'+q.name]=q.read_bytes()
    em=cache/'emscripten-license.txt'
    if em.exists():files['licenses/emscripten/LICENSE']=em.read_bytes()
    rust=Path(subprocess.check_output(['rustc','--print','sysroot'],text=True).strip())/'share/doc/rust'
    for name in ('LICENSE-APACHE','LICENSE-MIT','COPYRIGHT'):
        if (rust/name).is_file():files['licenses/rust/'+name]=(rust/name).read_bytes()
    return files
def package():
    dist.mkdir(exist_ok=True);cache.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=cache) as tmp:
        d=Path(tmp);a=d/(spec['id']+'-assets-game.gzla');archive(a,{**resources(),'asset.json':js({'schema':1,'id':spec['id'],**asset})})
        ref={**asset,'size':a.stat().st_size,'sha256':sha(a.read_bytes())}
        for pkg in spec['packages']:
            m={k:spec[k] for k in ['id','name','names','kind','category','platform','version','description','descriptions','color','runtime']};m.update(pkg);m.update(assets=[ref],schema=4,icon='icon.png')
            files={**notices(),'manifest.json':js(m),'icon.png':(R/'store/icon.png').read_bytes()}
            if pkg['tier']=='lite':files[pkg['entry']]=(cache/'arm'/pkg['target']/'release/mech-designer').read_bytes()
            else:
                web=cache/'player'
                for q in web.rglob('*'):
                    if q.is_file() and 'assets' not in q.relative_to(web).parts:files[q.relative_to(web).as_posix()]=q.read_bytes()
            p=d/('{}-{}-{}-{}.gzl'.format(spec['id'],spec['version'],pkg['target'],pkg['tier']));archive(p,files,pkg['entry'])
        for p in d.iterdir():shutil.copy2(p,dist/p.name)
    (dist/'SHA256SUMS.txt').write_bytes(sums({p.name:p.read_bytes() for p in dist.glob('*.gzl*')}))
    for p in sorted(dist.glob('*.gzl*')):print(p.name,p.stat().st_size,sha(p.read_bytes()))
def install_web():
    web=next(dist.glob('*-wasm32-unknown-emscripten-full.gzl'));a=next(dist.glob('*.gzla'));verify(web);verify(a)
    out=dist/'web';out.mkdir(exist_ok=True)
    for p,folder in [(web,out),(a,out/'assets')]:
        with zipfile.ZipFile(p) as z:
            for name in z.namelist():
                if name in ('manifest.json','CHECKSUMS','asset.json','icon.png') or name.startswith('licenses/'):continue
                dest=folder/name;dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(z.read(name))
    print(out/'index.html')
if __name__=='__main__':
    if sys.argv[1]=='stage':stage(cache/'player')
    elif sys.argv[1]=='verify':
        for p in sorted(dist.glob('*.gzl*')):verify(p);print('verified',p.name)
    elif sys.argv[1]=='all':package()
    elif sys.argv[1]=='install-web':install_web()
    else:raise SystemExit('stage | all | verify')
