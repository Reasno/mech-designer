"""Build the turntable master from the painted mechanical assemblies."""
bpy.ops.wm.open_mainfile(filepath=str(root/'mechs.blend'))
limits=[7900,6100,2350,2350,1300]
studio=col('COL_Studio_masters');bpy.context.scene.collection.children.link(studio)
mats=[next(o for o in bpy.data.objects if o.get('pigment')==k).data.materials[0] for k in range(4)]

def tris(ob):
    return sum(len(p.vertices)-2 for p in ob.data.polygons)

def apply_mod(ob,modifier):
    deps=bpy.context.evaluated_depsgraph_get()
    evaluated=ob.evaluated_get(deps)
    result=bpy.data.meshes.new_from_object(evaluated,preserve_all_data_layers=True,depsgraph=deps)
    ob.modifiers.clear();ob.data=result

def service_panel(surface,slot):
    # Fit a raised inspection cover to an actual supporting face. Its entire
    # footprint stays within the face and inherits that object's rigid joint.
    options=[p for p in surface.data.polygons if len(p.vertices)>=4 and p.area>.0010]
    if not options:return
    def rank(p):return p.area*(1+.28*abs(p.normal.x)+.30*max(-p.normal.y,0))
    f=max(options,key=rank);normal=f.normal.copy();center=f.center.copy()
    verts=[surface.data.vertices[k].co.copy() for k in f.vertices]
    edge=max((b-a for a,b in zip(verts,verts[1:]+verts[:1])),key=lambda v:v.length)
    u=edge.normalized();v=normal.cross(u).normalized()
    w=min(.068,max(abs((p-center).dot(u)) for p in verts)*.58)
    h=min(.042,max(abs((p-center).dot(v)) for p in verts)*.57)
    if min(w,h)<.012:return
    g=surface['group']
    def at(x,y,z):return center+u*x+v*y+normal*z
    corners=[(-.80,-1),(.80,-1),(1,-.66),(1,.66),(.80,1),(-.80,1),(-1,.66),(-1,-.66)]
    def plate(name,levels,pigment):
        positions=[at(w*x*s,h*y*s,z) for s,z in levels for x,y in corners]
        faces=[tuple(reversed(range(8))),tuple(range(len(positions)-8,len(positions)))]
        faces += [(i*8+j,i*8+(j+1)%8,(i+1)*8+(j+1)%8,(i+1)*8+j)
                  for i in range(len(levels)-1) for j in range(8)]
        mesh(name,positions,faces,pigment,g)
    plate('Inspection gasket',[(.99,.0007),(1,.0022)],1)
    plate('Service hatch',[(.95,.0023),(.88,.0044)],0)
    for x in (-.67,.67):
        for y in (-.60,.60):
            r=min(h*.15,.0048)
            tube('Captive fastener',at(x*w,y*h,.0044),at(x*w,y*h,.0060),r,r*.85,2,g,10)
    if slot in (0,2):
        for j in (-1,0,1):
            tube('Louver lip',at(-.39*w,j*h*.37,.0054),at(.39*w,j*h*.37,.0054),
                 min(.0026,h*.095),min(.0026,h*.095),1,g,6)

def face_detail(objects,slot,index):
    # Locate the actual outer skin in the assembled part; the large service
    # fittings follow its joint and stand proud of even the swept chest plates.
    from mathutils.bvhtree import BVHTree
    trees=[(o,BVHTree.FromPolygons([v.co for v in o.data.vertices],
               [p.vertices[:] for p in o.data.polygons])) for o in objects]
    def front(x,z):
        hits=[]
        for o,tree in trees:
            point,normal,_,dist=tree.ray_cast(Vector((x,-1,z)),Vector((0,1,0)))
            if point is not None:hits.append((dist,point,o))
        if not hits:return None
        _,pt,obj=min(hits,key=lambda h:h[0])
        return pt.y,obj['group']
    if slot==0:
        for side in (-1,1):
            x=side*(.077 if index!=5 else .096);z=.728 if index!=5 else .659
            found=front(x,z)
            if not found:continue
            y,g=found
            shell('Inset radiator bed',x,y-.008,z,.090,.029,.119,1,g,taper=.76)
            for j in range(4):
                zz=z-.035+j*.023
                tube('Armoured radiator vane',(x-side*.031,y-.023,zz-.006),
                     (x+side*.031,y-.025,zz+.007),.006,.007,2 if j==3 else 0,g,8)
            shell('Radiator telltale',x,y-.025,z-.049,.026,.012,.012,3,g)
    if slot==1:
        for side in (-1,1):
            x=side*(.186 if index in (4,5) else .150);z=.21 if index in (4,5) else .32
            found=front(x,z)
            if not found:continue
            y,g=found
            tube('Hub shoulder',(x,y+.004,z),(x,y-.018,z),.038,.033,1,g,16)
            tube('Stepped oil cap',(x,y-.018,z),(x,y-.030,z),.026,.022,2,g,16)
            tube('Cap slot',(x-.012,y-.032,z-.005),(x+.012,y-.032,z+.005),.003,.003,1,g,6)

for slot,key in enumerate(keys):
    for index in range(counts[slot]):
        source=bpy.data.collections['COL_'+key+str(index)]
        cur=col('Studio_'+key+str(index));studio.children.link(cur)
        original=list(source.objects)
        for o in original:
            copy=o.copy();copy.data=o.data.copy();cur.objects.link(copy)
        surfaces=sorted((o for o in original if o['pigment']==0),
                        key=lambda o:-sum(p.area for p in o.data.polygons))
        for surface in surfaces[:[10,8,5,5,3][slot]]:service_panel(surface,slot)
        face_detail(original,slot,index)
        for ob in list(cur.objects):
            points=[v.co for v in ob.data.vertices]
            span=max(max(p[i] for p in points)-min(p[i] for p in points) for i in range(3))
            mod=ob.modifiers.new('Machined edge radius','BEVEL')
            mod.width=min(.0046,span*.038);mod.segments=5
            mod.limit_method='ANGLE';mod.angle_limit=.20
            apply_mod(ob,mod)
        count=sum(tris(o) for o in cur.objects)
        ratio=min(1.,limits[slot]/max(count,1))
        for ob in list(cur.objects):
            if ratio<1.:
                mod=ob.modifiers.new('Turntable triangle budget','DECIMATE')
                mod.ratio=ratio;mod.use_collapse_triangulate=True;apply_mod(ob,mod)
        print('STUDIO',key,index,sum(tris(o) for o in cur.objects),flush=True)
        export([cur],assets/'models'/f'studio-{slot}-{index}.bin')
        # Collections are separately usable in the master; preview the reference
        # samples without drawing all thirty overlaid parts in its default view.
        studio.children.unlink(cur);cur.use_fake_user=True
for ob in list(bpy.context.scene.objects):
    if ob.type=='ARMATURE' or (ob.parent and ob.parent.type=='ARMATURE'):
        ob.hide_viewport=True;ob.hide_render=True
for j,build in enumerate(presets):
    for slot,part in enumerate(visual_parts(build)):
        source=bpy.data.collections[f'Studio_{keys[slot]}{part}']
        ob=instance(source,((j-1)*1.26,0,-.12 if build['parts'][1]==4 and slot!=1 else 0))
        ob.name=build['name']+' / '+keys[slot]
        bpy.context.scene.collection.objects.unlink(ob);studio.objects.link(ob)
save_source('mechs-studio.blend')
