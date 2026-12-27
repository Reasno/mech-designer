"""Silhouette-defining equipment fitted to the shared mechanical sockets."""
def discard(*prefixes):
    for o in list(cur.objects):
        if not prefixes or o.name.startswith(prefixes):bpy.data.objects.remove(o,do_unlink=True)

def hoop(name,c,u,v,r,inner,width,m=0,g='root',arc=2*pi):
    u,v=Vector(u),Vector(v);w=u.cross(v);c=Vector(c);n=16;verts=[];faces=[]
    for j in range(n+1):
        a=arc*j/n;rad=u*cos(a)+v*sin(a)
        for h,k in [(-width,r),(-width,inner),(width,inner),(width,r)]:
            verts.append(c+w*h+rad*k)
    for j in range(n):
        for k in range(4):
            a=j*4+k;b=j*4+(k+1)%4
            faces.append((a,b,b+4,a+4))
    if arc<2*pi:faces.extend([(3,2,1,0),(4*n,4*n+1,4*n+2,4*n+3)])
    mesh(name,verts,faces,m,g)

def seawall_leaf(side,bone):
    # Front silhouette from art/references/seawall-guard.jpg: high inner
    # chamfer, offset keel, graphite lip and a raised copper spring rail.
    outline=[(.35,-1.),(.96,-.68),(.90,.73),(.50,.91),(-.18,1.),(-.95,.61),(-.84,-.60)]
    def panel(name,scale,back,front,pigment):
        pts=[(side*(.262+u*.117*scale),y+.052*max(u,0),.685+v*.24*scale)
             for y in (back,front) for u,v in outline]
        n=len(outline)
        faces=[tuple(reversed(range(n))),tuple(range(n,2*n))]
        faces.extend((j,(j+1)%n,n+(j+1)%n,n+j) for j in range(n))
        if side<0:faces=[tuple(reversed(f)) for f in faces]
        mesh(name,pts,faces,pigment,bone)
    panel('Breakwater graphite rim',1.,-.097,-.151,1)
    panel('Breakwater enamel leaf',.87,-.153,-.161,0)
    top=(side*.249,-.177,.869);toe=(side*.299,-.164,.483)
    tube('Spring channel',top,toe,.019,.012,1,bone)
    tube('Copper return rail',top,toe,.014,.008,2,bone)
    for t in (.28,.37,.46,.55):
        a,b=Vector(top),Vector(toe)
        tube('Compression collar',a.lerp(b,t),a.lerp(b,t+.034),.018,.018,2,bone)
    shell('Charge window rim',side*.249,-.182,.852,.053,.032,.069,1,bone)
    shell('Charge window',side*.249,-.201,.853,.033,.009,.045,3,bone)

def profile(s,i):
    if s==0:
        if i==0:
            tube('Scanner mast',(0,.04,.94),(0,.05,1.03),.012,.018,1)
            shell('Survey dish',0,.05,1.04,.22,.105,.026,2)
        if i==1:
            discard('shoulder','sternum','breastplate','swept-fin')
            shell('Arrow cockpit',0,-.032,.70,.26,.38,.18,0,lean=.08)
            for k in (-1,1):tube('Swept spar',(k*.08,-.045,.72),(k*.40,.17,.85),.078,.009,0)
        if i==2:
            discard('Raised bib')
            for k in (-1,1):tube('Recoil slide',(k*.045,-.10,.67),(k*.085,-.13,.81),.018,.022,2)
        if i==3:
            discard('shoulder','raised-keel')
            shell('Battering shoulder',.26,-.012,.85,.22,.32,.29,0,lean=.09)
            tube('Shoulder ridge',(.19,-.13,.87),(.31,.09,1.03),.06,.027,2)
        if i==4:
            discard('shoulder','sternum','visor-shell','breastplate','raised-keel')
            shell('Ballast chest',0,0,.705,.39,.25,.27,1,taper=.74)
            shell('Hood',0,-.025,.930,.23,.19,.14,1,lean=-.025)
            for k,g in [(-1,'arm'),(1,'elbowR')]:
                shell('Shoulder cap',k*.251,.009,.807,.124,.14,.098,1)
                seawall_leaf(k,g)
        if i==5:shell('Counterweight',0,.13,.53,.30,.12,.10,1)
    if s==1 and i in (0,1):
        discard('foot','wheel','greave')
        for k in (-1,1):
            x=k*.149;g='footL' if k<0 else 'footR'
            if i==0:
                shell('Skate runner',x,-.05,.034,.047,.43,.044,2,g,lean=-.045)
                tube('Blade bridge',(x,.015,.105),(x,-.115,.045),.025,.025,1,g)
            else:
                hoop('Exposed tire',(x,0,.108),(0,1,0),(0,0,1),.107,.070,.032,1,g)
                for a in range(3):
                    t=a*2*pi/3;tube('Wheel spoke',(x,0,.108),(x,.083*cos(t),.108+.083*sin(t)),.018,.014,2,g)
    if s==1 and i==5:
        for o in cur.objects:
            if o.name.startswith(('field','hover')):
                for p in o.data.vertices:p.co.z+=.045
    if s==2 and i!=1:
        discard()
        shell('Back socket',0,.13,.72,.11,.11,.13,1)
        if i==0:
            tube('Bell nozzle',(0,.14,.74),(0,.33,.69),.038,.115,0)
            tube('Hot throat',(0,.329,.69),(0,.335,.688),.084,.082,3)
        if i==2:
            for k in (-1,1):
                tube('Swivel axle',(0,.15,.72),(k*.13,.17,.72),.023,.028,2)
                tube('Vector outlet',(k*.12,.14,.77),(k*.18,.24,.65),.038,.055,0)
        if i==3:
            hoop('Lift shroud',(0,.245,.735),(1,0,0),(0,1,0),.157,.113,.033)
            for j in range(5):
                a=j*2*pi/5;tube('Fan vane',(0,.245,.735),(.124*cos(a),.245+.124*sin(a),.735),.015,.027,2)
        if i==4:
            for k in (-1,1):
                x=k*.089;z=.70+k*.042
                tube('Pulse cylinder',(x,.14,z),(x,.31+k*.04,z),.047,.066,0)
                tube('Pulse ring',(x,.30+k*.04,z),(x,.32+k*.04,z),.071,.068,2)
        if i==5:
            shell('Vertical reservoir',0,.205,.76,.105,.16,.41,0,taper=.57)
            for z in (.64,.73,.82,.91):shell('Reservoir band',0,.21,z,.12,.17,.024,2)
    if s==3 and i in (0,1,4):
        discard();x=-.316;g='arm'
        shell('Wrist clamp',x,-.105,.576,.09,.12,.085,1,g)
        if i==0:
            tube('Pencil barrel',(x,-.13,.60),(x,-.39,.60),.032,.018,0,g)
            hoop('Sight ring',(x,-.19,.665),(1,0,0),(0,0,1),.055,.039,.012,2,g)
        if i==1:
            shell('Breech',x,-.15,.6,.16,.08,.084,0,g)
            for k in (-1,1):
                xx=x+k*.061;z=.60+k*.024
                tube('Independent barrel',(xx,-.16,z),(xx,-.33+k*.032,z),.031,.034,0,g)
                tube('Emitter rim',(xx,-.33+k*.032,z),(xx,-.34+k*.032,z),.03,.026,2,g)
        if i==4:hoop('Crescent cutter',(x,-.193,.582),(0,0,1),(0,1,0),.132,.084,.023,2,g,1.47*pi)
    if s==3 and i==2:
        for k in (-1,1):tube('Launch fork',(-.32+k*.048,-.10,.56),(-.32+k*.066,-.26,.62),.022,.009,0,'arm')
        tube('Canted disc',(-.32,-.185,.579),(-.32,-.179,.600),.070,.063,2,'arm',16)
        tube('Disc spindle',(-.32,-.180,.598),(-.32,-.175,.612),.024,.019,3,'arm')
    if s==2 and i==1:
        for k in (-1,1):
            hoop('Side intake',(k*.119,.094,.714),(0,1,0),(0,0,1),.041,.027,.011,2)
    if s==4 and i==3:
        discard();tube('Shoulder piston',(.23,.01,.78),(.32,.075,.93),.034,.052,2)
    if s==4 and i==5:
        discard();hoop('Shield hinge',(.27,-.04,.78),(0,1,0),(0,0,1),.085,.049,.016,2)
