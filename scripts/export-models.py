"""blender -b -P scripts/export-models.py -- white|paint. Blender is the mesh source."""
import bpy, math, sys, json, struct
from mathutils import Vector
from pathlib import Path
R=Path(__file__).resolve().parents[1]
PAINT=sys.argv[-1]=='paint'
assets=R/'assets'; root=assets/'blender'; previews=R/'art'/('painted' if PAINT else 'white')
for p in [root,previews,assets/'models',assets/'arenas']:p.mkdir(parents=True,exist_ok=True)
presets=json.loads((R/'art/studio-builds.json').read_text())
keys=['core','base','drive','arm','kit']; maps=['cutting-mat','paper-harbor','orbital-stand']
counts=[len(slot) for slot in json.loads((assets/'data/parts.json').read_text())['slots']]
offsets=[sum(counts[:s]) for s in range(len(keys))]
groups_order=['root','legL','legR','arm','shoulderL','shoulderR','elbowR','kneeL','kneeR','footL','footR','pod']
joints=json.loads((assets/'data/joints.json').read_text())
palette=[(.80,.77,.65),(.095,.12,.15),(.63,.33,.18),(.14,.73,.70)]
def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True);bpy.context.preferences.filepaths.save_version=0
def matset(atlas):
    out=[]
    for k,c in enumerate(palette):
        m=bpy.data.materials.new('Plastic.'+str(k));m.diffuse_color=(*c,1);m.use_nodes=True
        bs=m.node_tree.nodes.get('Principled BSDF');bs.inputs['Base Color'].default_value=(*((.77,.79,.8) if not PAINT else c),1)
        bs.inputs['Roughness'].default_value=.38
        if PAINT and atlas=='mechs':
            m.name=['Baked enamel','Graphite joint','Brushed copper','Optical window'][k]
            bs.inputs['Metallic'].default_value=[.36,.44,.84,.08][k]
            bs.inputs['Roughness'].default_value=[.30,.54,.25,.17][k]
        if PAINT:
            im=bpy.data.images.load(str(assets/'textures'/(atlas+'.png')),check_existing=True)
            tex=m.node_tree.nodes.new('ShaderNodeTexImage');tex.image=im;m.node_tree.links.new(tex.outputs['Color'],bs.inputs['Base Color'])
        out.append(m)
    return out
def col(name):
    return bpy.data.collections.new(name)
def mesh(name,v,f,m=0,bone='root'):
    me=bpy.data.meshes.new(name);me.from_pydata(v,[],f);me.update()
    ob=bpy.data.objects.new(name,me);cur.objects.link(ob);me.materials.append(mats[m]);ob['group']=bone;ob['pigment']=m
    uv=me.uv_layers.new(name='Atlas')
    for poly in me.polygons:
        axis=max(range(3),key=lambda a:abs(poly.normal[a]));a,b=[a for a in range(3) if a!=axis]
        vs=[me.vertices[me.loops[i].vertex_index].co for i in poly.loop_indices]
        amin=min(p[a] for p in vs);bmin=min(p[b] for p in vs)
        da=max(.001,max(p[a] for p in vs)-amin);db=max(.001,max(p[b] for p in vs)-bmin)
        for i,p in zip(poly.loop_indices,vs):
            u=.04+.42*(p[a]-amin)/da;w=.04+.42*(p[b]-bmin)/db
            uv.data[i].uv=(u+.5*(m%2),w+(.5 if m<2 else 0))
    return ob
def shell(name,x,y,z,w,d,h,m=0,bone='root',taper=.83,lean=0):
    xy=[(-.68,-1),(.68,-1),(1,-.64),(1,.64),(.68,1),(-.68,1),(-1,.64),(-1,-.64)]
    v=[(x+w*.5*xx*s,y+d*.5*yy*s+off,z+h*zz) for s,zz,off in [(taper,-.5,0),(1,-.28,0),(.97,.26,lean*.55),(taper*.94,.5,lean)] for xx,yy in xy]
    f=[tuple(reversed(range(8))),tuple(range(24,32))]+[(k*8+i,k*8+(i+1)%8,(k+1)*8+(i+1)%8,(k+1)*8+i) for k in range(3) for i in range(8)]
    return mesh(name,v,f,m,bone)
def tube(name,p,q,r,s,m=1,bone='root',n=8):
    p,q=Vector(p),Vector(q);nrm=(q-p).normalized();v=nrm.cross(Vector((1,0,0)) if abs(nrm.x)<.8 else Vector((0,1,0))).normalized();u=nrm.cross(v)
    vs=[t+rr*(v*math.cos(2*math.pi*i/n)+u*math.sin(2*math.pi*i/n)) for t,rr in [(p,r),(q,s)] for i in range(n)]
    fs=[tuple(reversed(range(n))),tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)]
    return mesh(name,vs,fs,m,bone)
def parts(slot,i):
    if slot==3 and i==6:return
    if hero(slot,i):return
    if slot==0:
        w=.36+i*.038;z=.70
        shell('sternum',0,0,z,w,.30,.32,0,taper=.66,lean=-.045)
        shell('breastplate',0,-.105,z+.035,w*.88,.155,.21,0,taper=.72)
        shell('waist',0,0,.507,.23,.21,.11,1)
        shell('collar',0,0,.856,.18,.17,.08,1)
        shell('visor-shell',0,-.025,.930,.20+i*.006,.19,.14 if i!=5 else .09,0,lean=-.025)
        shell('faceplate',0,-.118,.924,.157,.035,.066,1)
        shell('lens',0,-.139,.934,.107,.012,.026,3)
        for side in (-1,1):
            x=side*.28
            upper='shoulderL' if side<0 else 'shoulderR'
            lower='arm' if side<0 else 'elbowR'
            shell('shoulder',x,.008,.793,.145+i*.011,.20,.131,0,lean=.025 if i%2 else -.03)
            tube('hinge',(side*.18,0,.77),(x,0,.77),.065,.066,2)
            tube('upper',(x,0,.75),(x*1.11,-.015,.64),.049,.041,1,upper)
            shell('sleeve',x*1.11,-.035,.62,.104,.115,.14,0,lower)
            shell('glove',x*1.11,-.055,.54,.082,.096,.062,1,lower)
        if i in (0,1):
            for s in (-1,1):tube('swept-fin',(s*.19,.01,.80),(s*(.27+i*.03),.10,.89),.055,.008,0)
        if i in (3,4,5):shell('raised-keel',0,.112,.78,.14,.13,.24+i*.017,2)
    elif slot==1:
        for s in (-1,1):
            x=.127*s;g='legL' if s<0 else 'legR'
            if i==4:
                shell('track',s*.185,0,.167,.25,.59,.31,1,g,.78)
                shell('fender',s*.187,-.018,.284,.26,.53,.101,0,g)
                for y in (-.155,0,.155):tube('roadwheel',(s*.289,y,.145),(s*.305,y,.145),.089,.08,2,g)
                shell('suspension',s*.10,0,.30,.24,.30,.15,1,g);continue
            if i==5:
                for y in (-.15,.15):
                    tube('strut',(x,0,.43),(x*1.58,y,.21),.042,.055,1,g)
                    shell('hover',x*1.64,y,.169,.19,.24,.14,0,g);shell('field',x*1.64,y,.106,.15,.19,.034,3,g)
                continue
            knee=(x*1.13, -.135 if i==3 else -.042,.325);heel=(x*1.17,.095 if i==3 else .018,.099)
            shin='knee'+g[-1];foot='foot'+g[-1]
            tube('thigh',(x,0,.49),knee,.059,.052,1,g)
            shell('thigh-shell',x*1.06,knee[1]/2,.405,.115,.13,.14,0,g)
            tube('shin',knee,heel,.050,.034,1,shin)
            if i!=3:shell('greave',x*1.16,-.013,.215,.102+(i==2)*.038,.145,.20,0,shin)
            tube('knee-pin',(x*1.13-.049,knee[1],.325),(x*1.13+.049,knee[1],.325),.043,.043,2,g)
            shell('foot',x*1.17,-.045,.061,.15,.30 if i==0 else .235,.092,0,foot)
            if i==1:tube('wheel',(x-.065,-.035,.058),(x+.065,-.035,.058),.058,.058,1,foot)
            if i==3:
                for a in (-1,1):tube('toe',(x*1.17,0,.075),(x*1.17+a*.063,-.20,.022),.037,.009,1,g)
    elif slot==2:
        shell('spine',0,.166,.702,.22,.13,.23,1)
        for j in range(1+(i in (1,2,4))):
            x=(j-.5)*.145 if i in (1,2,4) else 0
            tube('thruster',(x,.208,.82),(x,.25,.59),.057+i*.006,.078+i*.006,0)
            tube('ring',(x,.25,.61),(x,.26,.568),.08+i*.006,.074+i*.006,2)
            tube('vent',(x,.261,.567),(x,.265,.561),.055,.048,3)
        if i>=3:
            for s in (-1,1):tube('wing',(0,.205,.73),(s*.19,.24,.83),.064,.022,0)
    elif slot==3:
        x=-.316;b='arm';shell('grip',x,-.10,.56,.09,.11,.10,1,b)
        if i in (2,4):
            tube('disc',(x-.035,-.168,.585),(x+.035,-.168,.585),.125,.125,2,b,12)
            tube('hub',(x-.045,-.168,.585),(x-.039,-.168,.585),.078,.078,3,b)
        else:
            shell('emitter',x,-.17,.60,.13+(i==5)*.09,.24+(i==3)*.23,.11+(i==5)*.07,0,b)
            if i==3:shell('rule',x,-.39,.61,.060,.34,.057,2,b)
            for j in range([1,2,1,1,1,3][i]):
                xx=x+(j-([1,2,1,1,1,3][i]-1)*.5)*.046
                tube('lens',(xx,-.29,.60),(xx,-(.49 if i==3 else .32),.60),.024,.018,3,b)
    else:
        x=.31
        if i in (0,2,4):
            tube('module',(x,.0,.75),(x+.065,.0,.75),.08+i*.014,.09+i*.015,0,n=10)
            tube('inset',(x+.064,.0,.75),(x+.074,.0,.75),.068+i*.011,.064+i*.010,3,n=10)
        else:
            shell('cartridge',x,.045,.806,.105+i*.014,.18,.12+i*.009,2)
            shell('indicator',x,.002,.865+i*.004,.105,.08,.036,3)
def arena_specs(i):
    # x,z plane, y=height in engine; ramp sign gives uphill direction along x.
    rows=[]
    def add(x,z,w,d,h,m=0,y=0,r=0,solid=True):rows.append([x,z,w,d,h,m,y,r,int(solid)])
    add(0,0,28,22,.36,0,-.36)
    for s in (-1,1):
        add(s*14.12,0,.24,22.5,.47,2,-.34);add(0,s*11.12,28,.24,.47,2,-.34)
        add(0,s*8.6,6,2,.025,3,0,0,False)
    if i==0:
        for s in (-1,1):add(s*5,0,3,2.6,.96,1)
        for n in range(-13,14):add(n,10.81,.05,.27 if n%5 else .59,.015,2,0,0,False)
    elif i==1:
        for s in (-1,1):
            for j in (-1,0,1):
                add(s*3.5,j*3.1,2.8,2.75,2.0 if j else 3.25,1)
            add(s*6.3,0,2.8,5,2,0,0,-s);add(s*10,s*6,1,1,3.4,2)
    else:
        for s in (-1,1):
            add(0,s*5,13,2.2,.38,1,2.42);add(s*6.5,0,2.1,8,.38,1,2.42)
            add(s*8.60,s*5,4.2,2.2,2.8,1,0,-s)
            for z in (-5,5):add(s*5.7,z,.7,.8,2.42,2)
    return rows
def cut_top(rect, mask):
    x0,z0,x1,z1=rect; xa,za,xb,zb=mask
    l,t,r,b=max(x0,xa),max(z0,za),min(x1,xb),min(z1,zb)
    if r-l<1e-6 or b-t<1e-6:return [rect]
    return [q for q in [(x0,z0,l,z1),(r,z0,x1,z1),(l,z0,r,t),(l,b,r,z1)] if q[2]-q[0]>1e-6 and q[3]-q[1]>1e-6]

def cub(a,previous):
    x,z,w,d,h,m,b,r,_=a;v=[]
    for top in [0,1]:
        for sx,sz in [(-1,-1),(-1,1),(1,1),(1,-1)]:
            zz=b+top*(h if not r or sx==r else .005)
            v.append((x+sx*w*.5,-(z+sz*d*.5),zz))
    f=[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    rect=(x-w/2,z-d/2,x+w/2,z+d/2);tiles=[rect]
    if not r:
        for px,pz,pw,pd,ph,_,pb,pr,_ in previous:
            if not pr and abs(ph+pb-h-b)<1e-6:
                mask=(px-pw/2,pz-pd/2,px+pw/2,pz+pd/2)
                tiles=[part for q in tiles for part in cut_top(q,mask)]
    if tiles==[rect]:return mesh('surface',v,f,int(m))
    del f[1]
    for l,t,rr,bb in tiles:
        f.append(tuple(range(len(v),len(v)+4)))
        v.extend([(l,-t,b+h),(l,-bb,b+h),(rr,-bb,b+h),(rr,-t,b+h)])
    ob=mesh('surface',v,f,int(m));me=ob.data;uv=me.uv_layers.active.data
    # Crop the original face UVs rather than stretching a tile over each cut.
    for poly in list(me.polygons)[5:]:
        for li in poly.loop_indices:
            xx,yy,_=me.vertices[me.loops[li].vertex_index].co
            uv[li].uv=(.04+.42*(xx-rect[0])/w+.5*(int(m)%2),.04+.42*(yy+rect[3])/d+(.5 if m<2 else 0))
    return ob
def instance(c,pos):
    o=bpy.data.objects.new(c.name,None);o.instance_type='COLLECTION';o.instance_collection=c;o.location=pos;bpy.context.scene.collection.objects.link(o);return o
def camera_setup(pivot,span):
    sc=bpy.context.scene;v=Vector(pivot);sc.render.engine='CYCLES';sc.cycles.samples=3;sc.cycles.use_denoising=True
    world=bpy.data.worlds.new('Studio');world.use_nodes=True;world.node_tree.nodes['Background'].inputs[0].default_value=(.39,.43,.46,1);sc.world=world
    cam=bpy.data.cameras.new('Review');ob=bpy.data.objects.new('Review',cam);sc.collection.objects.link(ob);cam.type='ORTHO';cam.ortho_scale=span
    ob.location=v+Vector((1.75,-2.9,1.38))*span;ob.rotation_euler=(v-ob.location).to_track_quat('-Z','Y').to_euler();sc.camera=ob
    for name,offset,power in [('Key',(-2,-3,4),270),('Soft',(3,1,2),140)]:
        l=bpy.data.lights.new(name,'AREA');l.energy=power*span**2;l.shape='DISK';l.size=span*2
        o=bpy.data.objects.new(name,l);sc.collection.objects.link(o);o.location=v+Vector(offset)*span;o.rotation_euler=(v-o.location).to_track_quat('-Z','Y').to_euler()
    sc.render.resolution_x=640;sc.render.resolution_y=480;sc.render.resolution_percentage=100
def render(name):
    bpy.context.scene.render.filepath=str(previews/(name+'.png'));bpy.ops.render.render(write_still=True)
def save_source(filename):
    if PAINT:
        bpy.ops.file.pack_all()
        for image in bpy.data.images:
            if image.source!='FILE':continue
            image.filepath='//../textures/'+Path(image.filepath).name
            for packed in image.packed_files:
                packed.filepath=image.filepath
    bpy.context.scene.render.filepath='//'
    bpy.ops.wm.save_as_mainfile(filepath=str(root/filename),relative_remap=False)
def visual_parts(config):
    p=config['parts'];return [*p[:4],[1,0,2,3,5,4][p[0]]]
def rig_sample(cols,config,index):
    rigdata=bpy.data.armatures.new('Joints.'+config['name']);rig=bpy.data.objects.new('ARM_'+config['name'],rigdata);bpy.context.scene.collection.objects.link(rig)
    bpy.context.view_layer.objects.active=rig;rig.select_set(True);bpy.ops.object.mode_set(mode='EDIT')
    core,base,*_=visual_parts(config);drop=-.12 if base==4 else 0
    def bone(key,p,parent=None):
        b=rigdata.edit_bones.new(key);b.head=p;b.tail=(p[0],p[1],p[2]+.12)
        if parent:b.parent=rigdata.edit_bones[parent]
    bone('root',(0,0,.48))
    bone('torso',(0,0,.48+drop),'root')
    bone('pod',(-.304,.03,.765+drop),'torso')
    for s,suffix in [(-1,'L'),(1,'R')]:
        (x,y,z),(a,b,c)=joints['cores'][core]
        bone('shoulder'+suffix,(s*x,y,z+drop),'torso')
        bone('arm' if s<0 else 'elbowR',(s*a,b,c+drop),'shoulder'+suffix)
        points=[(s*x,y+(s*.056*max(0,1-z/.46) if base==3 else 0),z) for x,y,z in joints['bases'][base]]
        bone('leg'+suffix,points[0],'root')
        bone('knee'+suffix,points[1],'leg'+suffix)
        bone('foot'+suffix,points[2],'knee'+suffix)
    bpy.ops.object.mode_set(mode='OBJECT');rig.location.x=(index-1)*1.26
    for s,n in enumerate(visual_parts(config)):
        for original in cols[offsets[s]+n].objects:
            copy=original.copy();bpy.context.scene.collection.objects.link(copy);copy.parent=rig
            if config['parts'][1]==4 and s!=1:copy.location.z=-.12
            group=copy.vertex_groups.new(name='torso' if copy['group']=='root' else copy['group']);group.add(list(range(len(copy.data.vertices))),1.,'REPLACE')
            bind=copy.modifiers.new('Rigid joints','ARMATURE');bind.object=rig
    clips=json.loads((assets/'data/motion.json').read_text());rig.animation_data_create()
    for clip,frames in clips.items():
        action=bpy.data.actions.new(config['name']+' / '+clip);action.use_fake_user=True;rig.animation_data.action=action
        for t,rootangle,lift,left,right,arm in frames:
            angles=[('torso',rootangle),('legL',left),('legR',right),('shoulderL',arm*.7),('arm',arm*.3),('shoulderR',-arm*.35),('elbowR',min(0,arm*.25)),('kneeL',max(0,-left)*.8),('kneeR',max(0,-right)*.8),('footL',-left*.4),('footR',-right*.4),('pod',arm*.12)]
            for k,a in angles:
                pb=rig.pose.bones[k];pb.rotation_mode='XYZ';pb.rotation_euler.x=a if base<4 or not k.startswith(('leg','knee','foot')) else 0
                pb.keyframe_insert(data_path='rotation_euler',frame=1+round(t*60),group=k)
            pb=rig.pose.bones['root'];pb.location.y=lift;pb.keyframe_insert(data_path='location',frame=1+round(t*60),group='root')
    rig.animation_data.action=bpy.data.actions[config['name']+' / idle'];bpy.context.scene.frame_set(1)
def export(collections,filename):
    # Triangle soup interleaved position, UV, baked directional shade. Converted to Y-up +Z forward.
    buf=bytearray(b'MDK1'+struct.pack('<I',len(collections)))
    for c in collections:
        groups={}
        for o in c.objects:
            me=o.data;me.calc_loop_triangles();uv=me.uv_layers.active.data
            for tri in me.loop_triangles:
                n=tri.normal;light=max(.55,min(1,.76+.17*n.z-.09*n.y-.09*n.x))
                g=groups.setdefault(o['group'],bytearray())
                for vi,li in zip(tri.vertices,tri.loops):
                    if me.polygons[tri.polygon_index].use_smooth:
                        n=me.corner_normals[li].vector;light=max(.55,min(1,.76+.17*n.z-.09*n.y-.09*n.x))
                    x,y,z=me.vertices[vi].co;u,v=uv[li].uv;g.extend(struct.pack('<5fB',x,z,-y,u,1-v,round(light*255)))
        buf.extend(struct.pack('B',len(groups)))
        for name,bb in groups.items():
            buf.extend(struct.pack('<BI',groups_order.index(name),len(bb)//21));buf.extend(bb)
    filename.write_bytes(buf)
def proxy_mesh(original,points,faces):
    me=bpy.data.meshes.new(original.name+' profile');me.from_pydata(points,[],faces);me.update()
    uv=me.uv_layers.new(name='Atlas');pigment=original['pigment']
    for poly in me.polygons:
        for corner,li in enumerate(poly.loop_indices):
            u,v=[(.08,.08),(.42,.08),(.42,.42),(.08,.42)][corner%4]
            uv.data[li].uv=(u+.5*(pigment%2),v+(.5 if pigment<2 else 0))
    return me

def sleeve_lod(original,level):
    # Retain full-length ends and cross section instead of collapsing a long
    # barrel or strut to a spike. Tube/skin/shell all store ordered rings.
    src=original.data; n=len(src.polygons[0].vertices); stacks=len(src.vertices)//n
    count=min(n,6 if level==1 else 4)
    if original.name.startswith('Fan vane') and level==2:count=3
    rows=[0,stacks-1]
    if original.name.startswith('Scapular intake') and stacks>2:rows.insert(1,stacks//2)
    points=[src.vertices[k*n+round(j*n/count)%n].co.copy() for k in rows for j in range(count)]
    faces=[tuple(reversed(range(count))),tuple(range(len(points)-count,len(points)))]
    for k in range(len(rows)-1):
        for j in range(count):
            a=k*count+j;b=k*count+(j+1)%count;faces.append((a,b,b+count,a+count))
    return proxy_mesh(original,points,faces)

def ring_lod(original, level):
    # Sweep a smaller section along the same authored rim. A decimator does
    # not know that an open sight or wheel is the identifying feature.
    source=original.data
    verts=source.vertices
    assert len(verts)==68
    closed=not original.name.startswith('Crescent cutter')
    small=original.name.startswith('Side intake')
    count=(6 if level==1 else 5) if small else (10 if level==1 else 7)
    ends=count if closed else count+1
    points=[];faces=[]
    for j in range(ends):
        q=round(16*j/count)*4
        row=[verts[q+k].co.copy() for k in range(4)]
        points.extend(row if level==1 and not small else [row[0],(row[1]+row[2])*.5,row[3]])
    stride=4 if level==1 and not small else 3
    for j in range(count):
        nxt=(j+1)%ends
        for k in range(stride):
            h=(k+1)%stride
            faces.append((j*stride+k,j*stride+h,nxt*stride+h,nxt*stride+k))
    if not closed:faces.extend([tuple(reversed(range(stride))),tuple(range(count*stride,(count+1)*stride))])
    return proxy_mesh(original,points,faces)

if sys.argv[-1]=='studio':
    exec(compile((R/'scripts/studio-models.py').read_text(),'studio-models.py','exec'))
    sys.exit(0)
if sys.argv[-1]=='lod':
    bpy.ops.wm.open_mainfile(filepath=str(root/'mechs.blend'))
    for level,ratio in [(1,.55),(2,.24)]:
        cols=[]
        for s in keys:
            for i in range(counts[keys.index(s)]):
                src=bpy.data.collections['COL_'+s+str(i)];dest=col('LOD'+str(level)+'_'+s+str(i));cols.append(dest)
                work=col('TEMP');bpy.context.scene.collection.children.link(work)
                objects=list(src.objects)
                tiny=('Guard fixing','Finger knuckle','Curled fingertip','Opposing thumb','Shoulder slot','Cooling slot','Rear clasp','Deck louvre','Winch grooves')
                objects=[o for o in objects if not o.name.startswith(tiny)]
                if level==2:objects=[o for o in objects if not o.name.startswith(('Tread shoe','Wheel rim','Disc bezel','Cluster lens','Ankle pivot cap','Hock cap','Temple cap'))]
                elif s=='base' and i==4:
                    shoes=[o for o in objects if o.name.startswith('Tread shoe')]
                    objects=[o for o in objects if o not in shoes[1::2]]
                budget=([610,475,155,155,95] if level==1 else [280,225,66,71,48])[keys.index(s)]
                rims=[o for o in objects if o.name.startswith(('Shield hinge','Exposed tire','Sight ring','Lift shroud','Crescent cutter','Side intake'))]
                for original in rims:
                    me=ring_lod(original,level)
                    item=bpy.data.objects.new(original.name,me);item['group']=original['group'];dest.objects.link(item)
                    budget-=sum(len(p.vertices)-2 for p in me.polygons)
                objects=[o for o in objects if o not in rims]
                sleeves=[o for o in objects if o.name.startswith(('Scapular intake','Ventral exhaust','Pencil barrel','Wrist clamp','Fan vane','Cutter insert','Winch spool'))]
                for original in sleeves:
                    me=sleeve_lod(original,level)
                    item=bpy.data.objects.new(original.name,me);item['group']=original['group'];dest.objects.link(item)
                    budget-=sum(len(p.vertices)-2 for p in me.polygons)
                objects=[o for o in objects if o not in sleeves]
                source=sum(len(p.vertices)-2 for o in objects for p in o.data.polygons)
                local_ratio=min(ratio,(budget-.6*len(objects))/max(1,source))
                for original in objects:
                    o=original.copy();work.objects.link(o)
                    tr=o.modifiers.new('Triangles','TRIANGULATE');mod=o.modifiers.new('Distance detail','DECIMATE');mod.ratio=max(.02,local_ratio);mod.use_collapse_triangulate=True
                    dep=bpy.context.evaluated_depsgraph_get();evaluated=o.evaluated_get(dep);me=bpy.data.meshes.new_from_object(evaluated,preserve_all_data_layers=True,depsgraph=dep)
                    if me.polygons:
                        item=bpy.data.objects.new(original.name,me);item['group']=original['group'];dest.objects.link(item)
                    bpy.data.objects.remove(o,do_unlink=True)
                bpy.data.collections.remove(work)
        export(cols,assets/'models'/('parts-lod'+str(level)+'.bin'))
    sys.exit(0)
exec(compile((R/'scripts/hero-parts.py').read_text(),'hero-parts.py','exec'))
exec(compile((R/'scripts/part-profiles.py').read_text(),'part-profiles.py','exec'))
if '--arenas' not in sys.argv:
    reset();mats=matset('mechs');cols=[]
    for s in range(5):
        for i in range(counts[s]):
            cur=col('COL_'+keys[s]+str(i));cur.use_fake_user=True;parts(s,i);profile(s,i);cols.append(cur)
    cam_pivot=(0,0,.5);camera_setup(cam_pivot,1.48)
    if sys.argv[-1]=='measure':
        for q in presets:
            triangles=[sum(sum(len(p.vertices)-2 for p in ob.data.polygons) for ob in cols[offsets[s]+n].objects) for s,n in enumerate(visual_parts(q))]
            print(q['name'],triangles,sum(triangles))
        sys.exit(0)
    sc=bpy.context.scene
    sc.render.resolution_x=800;sc.render.resolution_y=900;sc.cycles.samples=12
    sc.world.node_tree.nodes['Background'].inputs['Strength'].default_value=.32
    bpy.data.lights['Key'].energy*=4.8;bpy.data.lights['Key'].size*=.78
    bpy.data.lights['Soft'].energy*=2.0
    if not PAINT:
        for m,c in zip(mats,[.72,.075,.28,.16]):
            m.diffuse_color=(c,c,c,1);bs=m.node_tree.nodes.get('Principled BSDF');bs.inputs['Base Color'].default_value=(c,c,c,1);bs.inputs['Roughness'].default_value=.51
            ao=m.node_tree.nodes.new('ShaderNodeAmbientOcclusion');ao.inputs['Color'].default_value=(c,c,c,1);ao.inputs['Distance'].default_value=.046
            m.node_tree.links.new(ao.outputs['Color'],bs.inputs['Base Color'])
    # Studio floor is confined to the review renders.
    bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,-.002));floor=bpy.context.object
    floor_mat=bpy.data.materials.new('Studio floor');floor_mat.diffuse_color=(.39,.40,.40,1);floor.data.materials.append(floor_mat)
    for i,q in enumerate(presets):
        pivot=Vector((0,0,.49 if i!=2 else .35))
        def view(direction):
            ob=sc.camera;ob.location=pivot+Vector(direction);ob.rotation_euler=(pivot-ob.location).to_track_quat('-Z','Y').to_euler()
        sc.camera.data.ortho_scale=1.11 if i!=2 else .91
        view([(-1.65,-4,.70),(-.95,-4,.52),(2.35,-4,1.22)][i])
        obs=[instance(cols[offsets[s]+n],(0,0,-.12 if q['parts'][1]==4 and s!=1 else 0)) for s,n in enumerate(visual_parts(q))]
        if '--skip-stills' not in sys.argv:render(['paper-swallow','copper-rule','little-bastion'][i])
        if not PAINT and '--skip-stills' not in sys.argv:
            for direction,tag in [((-4,0,.32),'side'),((1.2,4,.78),'rear')]:
                view(direction)
                render(['paper-swallow','copper-rule','little-bastion'][i]+'-'+tag)
        for ob in obs:bpy.data.objects.remove(ob,do_unlink=True)
    bpy.data.objects.remove(floor,do_unlink=True)
    for i,q in enumerate(presets):rig_sample(cols,q,i)
    view((.25,-4,.67))
    bpy.context.scene.camera.data.ortho_scale=4.45
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type=='VIEW_3D':
                space=area.spaces.active;space.region_3d.view_distance=3.95;space.region_3d.view_location=(0,0,.49)
                space.region_3d.view_rotation=sc.camera.rotation_euler.to_quaternion();space.region_3d.view_perspective='ORTHO'
                space.overlay.show_overlays=False;space.shading.color_type='MATERIAL';space.shading.show_cavity=True;space.shading.cavity_type='WORLD'
    save_source('mechs.blend' if PAINT else 'mechs-white.blend')
    if PAINT:export(cols,assets/'models'/'parts.bin')
    if '--mechs' in sys.argv:sys.exit(0)
reset();cols=[];allrows=[];camera_setup((0,0,.5),34.5)
for i,name in enumerate(maps):
    mats=matset(name);cur=col('COL_'+name);cur.use_fake_user=True;rows=arena_specs(i);allrows.append(rows)
    for j,row in enumerate(rows):cub(row,rows[:j])
    cols.append(cur);ob=instance(cur,(0,0,0));render(name);bpy.data.objects.remove(ob,do_unlink=True)
for i,c in enumerate(cols):instance(c,((i-1)*30,0,0))
bpy.context.scene.camera.data.ortho_scale=100
save_source('arenas.blend' if PAINT else 'arenas-white.blend')
export(cols,assets/'models'/'arenas.bin')
(assets/'arenas'/'layout.json').write_text(json.dumps(allrows,separators=(',',':')))
