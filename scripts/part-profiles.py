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
            stack('Arrow cockpit',[(0,-.119,.57,.020,.035),(0,-.088,.68,.097,.106),
                  (0,-.044,.78,.139,.119),(0,.003,.84,.067,.070)],n=12,p=.47)
            tube('Dorsal crest',(0,.035,.916),(0,.072,1.04),.033,.009,0)
            for k in (-1,1):tube('Swept spar',(k*.08,-.045,.72),(k*.40,.17,.85),.078,.009,0)
        if i==2:
            discard('Raised bib')
            for k in (-1,1):
                tube('Recoil slide',(k*.043,-.124,.648),(k*.060,-.131,.80),.019,.019,2)
                shell('Slide stop',k*.043,-.124,.65,.048,.035,.031,1)
        if i==3:
            discard('shoulder','raised-keel')
            shell('Battering shoulder',.26,-.012,.883,.22,.32,.315,0,lean=.09)
            tube('Shoulder ridge',(.19,-.13,.87),(.31,.09,1.03),.06,.027,2)
        if i==4:
            discard('shoulder','sternum','visor-shell','breastplate','raised-keel')
            # Outer shells share the livery's lacquer slot; graphite remains
            # in the waist, hinges and shield rim as the mechanical frame.
            shell('Ballast chest',0,0,.705,.39,.25,.27,0,taper=.74)
            shell('Chest reveal',0,-.113,.585,.31,.035,.055,1)
            shell('Hood',0,-.025,.930,.23,.19,.14,0,lean=-.025)
            for k,g in [(-1,'arm'),(1,'elbowR')]:
                shell('Shoulder cap',k*.251,.009,.807,.124,.14,.098,0)
                seawall_leaf(k,g)
        if i==5:
            shell('Counterweight',0,.13,.53,.30,.12,.10,1)
            discard('Observation dome')
            stack('Recessed cupola',[(0,.011,.751,.103,.080),(0,.011,.784,.102,.080),
                   (0,.012,.823,.083,.064),(0,.015,.848,.048,.038)],n=16,p=.88)
            shell('Cupola optic',0,-.063,.796,.078,.022,.024,3)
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
        discard('field','hover')
        for k in (-1,1):
            g='legL' if k<0 else 'legR'
            for y in (-.16,.16):
                x=k*.209
                stack('Float housing',[(x,y,.166,.063,.076),(x,y,.183,.099,.111),
                      (x,y,.205,.100,.111),(x,y,.242,.073,.079),(x,y,.260,.031,.037)],0,g,n=12,p=.94)
                tube('Field plate',(x,y,.163),(x,y,.161),.063,.056,3,g,12)
    if s==2 and i!=1:
        discard()
        shell('Back socket',0,.13,.72,.11,.11,.13,1)
        if i==0:
            # Outer flare and a recessed, dark inner cone; keep the lip open.
            rings=[(.14,.74,.038),(.26,.710,.080),(.33,.69,.115),(.33,.69,.092),(.21,.722,.031)]
            n=12
            verts=[(r*cos(2*pi*j/n),y,z+r*sin(2*pi*j/n)) for y,z,r in rings for j in range(n)]
            for start,end,mat_id in [(0,2,0),(2,3,2),(3,4,1)]:
                mesh('Nozzle wall',verts[start*n:(end+1)*n],[(k*n+j,(k+1)*n+j,(k+1)*n+(j+1)%n,k*n+(j+1)%n)
                     for k in range(end-start) for j in range(n)],mat_id)
            tube('Hot throat',(0,.207,.722),(0,.212,.722),.029,.029,3)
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
        if i==4:
            hoop('Crescent cutter',(x,-.193,.582),(0,0,1),(0,1,0),.132,.084,.023,2,g,1.47*pi)
            for angle in (0,1.47*pi):
                y=-.193+.107*sin(angle);z=.582+.107*cos(angle)
                tube('Cutter insert',(x-.024,y,z),(x-.029,y,z),.014,.011,3,g,10)
    if s==3 and i==2:
        for k in (-1,1):
            tube('Launch fork',(-.32+k*.024,-.10,.55),(-.32+k*.046,-.244,.645),.026,.014,0,'arm')
        a=Vector((-.32,-.184,.619));v=Vector((.79,.17,.59)).normalized()
        tube('Canted disc',a-v*.014,a+v*.014,.080,.077,2,'arm',16)
        tube('Disc spindle',a+v*.014,a+v*.024,.030,.021,1,'arm',12)
    if s==3 and i==5:
        discard('Cluster lens')
        for y in (-.062,.015):
            tube('Mount clevis',(-.304,y,.811),(-.312,y,.871),.015,.012,1,'pod')
        tube('Mount bridge',(-.312,-.073,.873),(-.312,.026,.873),.022,.022,0,'pod')
        for k in (-1,1):
            for j in (-1,1):
                x=-.304+k*.030;z=.775+j*.022
                tube('Port ring',(x,-.092,z),(x,-.101,z),.020,.019,2,'pod',10)
                tube('Port lens',(x,-.101,z),(x,-.103,z),.014,.014,3,'pod',10)
    if s==3 and i==6:
        # Recolorable shell around a side-mounted copper reel. The angular
        # jaws are kept as individual solids so the negative space survives LOD.
        x=-.324;g='arm'
        shell('Grapple chassis',x,-.156,.600,.16,.215,.123,1,g)
        shell('Grapple dorsal shell',x+.008,-.148,.654,.174,.182,.061,0,g,taper=.79)
        shell('Grapple lower panel',x+.014,-.162,.551,.146,.188,.055,0,g,taper=.80)
        tube('Winch spool',(x-.077,-.137,.604),(x-.144,-.137,.604),.063,.063,2,g,16)
        for u in range(4):
            q=x-.083-u*.016
            tube('Winch grooves',(q,-.137,.604),(q-.003,-.137,.604),.067,.067,1 if u in (0,3) else 2,g,16)
        tube('Cable guide',(x-.102,-.164,.577),(x-.041,-.254,.584),.015,.012,3,g,8)
        shell('Grapple latch',x,-.272,.596,.050,.126,.047,1,g)
        for k in (-1,1):
            a=(x+k*.050,-.237,.607);b=(x+k*.082,-.319,.607);c=(x+k*.039,-.403,.607)
            tube('Grapple jaw arm',a,b,.033,.028,0,g,6)
            tube('Grapple inward tip',b,c,.028,.020,0,g,6)
        tube('Grapple contact',(x,-.322,.597),(x,-.339,.597),.020,.014,3,g)
    if s==2 and i==1:
        for k in (-1,1):
            hoop('Side intake',(k*.158,.197,.704),(0,1,0),(0,0,1),.042,.028,.011,2)
    if s==4 and i==3:
        discard()
        a=Vector((.23,.01,.78));b=Vector((.32,.075,.93))
        tube('Piston stem',a,a.lerp(b,.55),.019,.019,2)
        tube('Piston collar',a.lerp(b,.43),a.lerp(b,.55),.045,.045,2)
        tube('Shoulder piston',a.lerp(b,.55),b,.032,.045,2)
    if s==4 and i==5:
        discard();hoop('Shield hinge',(.27,-.04,.78),(0,1,0),(0,0,1),.085,.049,.016,2)
        for y in (-.083,.003):shell('Hinge lug',.268,y,.706,.029,.027,.035,2)
    if s==4 and i==2:
        tube('Buckler stud',(.296,0,.592),(.307,0,.592),.016,.012,2,'elbowR')
    if s==4 and i==1:
        tube('Wingtip edge',(.254,.055,.813),(.322,.097,.880),.012,.005,2)
        skin('Wingtip extension',[(.255,.036,.81,.036,.012),(.282,.054,.836,.047,.013),
             (.321,.089,.877,.012,.006)],3,n=10,axis=(1,0,0))
