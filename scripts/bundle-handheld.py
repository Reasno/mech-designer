"""Assemble the verified Runtime 1 packages for direct R36S installation."""
import hashlib
import json
import runpy
import stat
import tempfile
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).resolve().parents[1]
pack=runpy.run_path(str(root/'scripts/pack.py'))
dist=pack['dist']; spec=pack['spec']; version=spec['version']
app=dist/f"{spec['id']}-{version}-aarch64-unknown-linux-gnu-lite.gzl"
resources=dist/f"{spec['id']}-assets-game.gzla"
web=dist/f"{spec['id']}-{version}-wasm32-unknown-emscripten-full.gzl"
for p in (app,resources,web):pack['verify'](p)
with ZipFile(app) as z:
    files={n:z.read(n) for n in z.namelist() if n!='CHECKSUMS'}
m=json.loads(files['manifest.json'])
ref,=m.pop('assets'); m['schema']=2
files['manifest.json']=pack['js'](m)
with ZipFile(resources) as z:
    for n in z.namelist():
        if n in ('asset.json','CHECKSUMS'):continue
        key=ref['mount']+'/'+n
        assert key not in files
        files[key]=z.read(n)
files['CHECKSUMS']=pack['sums'](files)
direct=dist/'r36s-direct';direct.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=dist) as d:
    tmp=Path(d);p=tmp/f'Mech-Designer-R36S-{version}.gzl'
    with ZipFile(p,'w',compression=ZIP_DEFLATED) as z:
        for name,data in sorted(files.items()):
            i=ZipInfo(name,(2024,1,1,0,0,0));i.create_system=3;i.compress_type=ZIP_DEFLATED
            i.external_attr=(stat.S_IFREG|(0o755 if name==m['entry'] else 0o644))<<16
            z.writestr(i,data)
    with ZipFile(p) as z:
        assert z.testzip() is None and all(z.read(n)==b for n,b in files.items())
        assert z.getinfo(m['entry']).external_attr>>16 & 0o111
    checksum=hashlib.sha256(p.read_bytes()).hexdigest()
    launcher=tmp/'安装机甲设计师.command'
    template=(root/'scripts/install-r36s.command.in').read_text()
    assert template.count('@PACKAGE_SHA256@')==1
    launcher.write_text(template.replace('@PACKAGE_SHA256@',checksum).replace('Mech-Designer-R36S-0.1.0.gzl',p.name))
    launcher.chmod(0o755)
    bundle=tmp/'Mech-Designer-R36S-Installer.zip'
    with ZipFile(bundle,'w',ZIP_DEFLATED) as z:
        for f in (p,launcher):z.write(f,'Mech-Designer-R36S/'+f.name)
    general=tmp/f'Mech-Designer-{version}.zip'
    with ZipFile(general,'w',ZIP_DEFLATED) as z:
        for f in (app,web,resources,dist/'SHA256SUMS.txt',root/'README.md'):z.write(f,f.name)
    for archive in (bundle,general):
        with ZipFile(archive) as z:assert z.testzip() is None
    for f in (p,launcher,bundle,general):f.replace((direct if f in (p,launcher) else dist)/f.name)
print(f'{p.name}  {checksum}  {len(files)-1} installed files')
