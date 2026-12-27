"""Reference-shaped modular masters. Coordinates are in the common assembly space.

Loaded by export-models.py, using its mesh writer, palette and rigid groups.
Radii in a section are half-widths. Profiles run from the first socket to the last.
"""
from math import sin, cos, pi, copysign

def skin(name, sections, pigment=0, group='root', n=16, power=.77, smooth=True, axis=None):
    density=.82 if cur.name in ('COL_core2','COL_base2','COL_arm3','COL_kit2') else .74
    n=max(6,2*round(n*density/2))
    axis=Vector(axis) if axis else (Vector(sections[-1][:3])-Vector(sections[0][:3])).normalized()
    x=Vector((1,0,0)) if abs(axis.x)<.82 else Vector((0,1,0))
    y=axis.cross(x).normalized();x=y.cross(axis)
    vertices=[]
    for a,b,c,w,d in sections:
        center=Vector((a,b,c))
        for j in range(n):
            t=2*pi*j/n;u,v=cos(t),sin(t)
            vertices.append(center+x*(w*copysign(abs(u)**power,u))+y*(d*copysign(abs(v)**power,v)))
    end=len(vertices)-n
    faces=[tuple(reversed(range(n))),tuple(range(end,end+n))]
    faces += [(k+j,k+(j+1)%n,k+n+(j+1)%n,k+n+j) for k in range(0,end,n) for j in range(n)]
    ob=mesh(name,vertices,faces,pigment,group)
    if smooth:
        for p in list(ob.data.polygons)[2:]:p.use_smooth=True
        for e in ob.data.edges:
            i,j=e.vertices
            if max(i,j)<n or min(i,j)>=end:e.use_edge_sharp=True
    return ob

def barrel(name,a,b,r,profile,m=0,g='root',n=16,p=1,aspect=1):
    a,b=Vector(a),Vector(b)
    return skin(name,[(*a.lerp(b,t),r*k,r*k*aspect) for t,k in profile],m,g,n,p)

lip=[(0,.82),(.12,1),(.83,1),(1,.85)]
armor=[(0,.68),(.09,.91),(.31,1),(.77,.90),(.95,.78),(1,.64)]
def pin(name,s,x,y,z,r,g='root',width=.043):
    def at(dx):return (s*(x+dx),y,z)
    barrel(name+' bearing',at(-width),at(width),r,lip,1,g)
    barrel(name+' cap',at(width),at(width+.009),r*.75,lip,2,g,12)

def stack(name,rows,m=0,g='root',n=20,p=.72):
    return skin(name,rows,m,g,n,p,axis=(0,0,1))

def hand(s,x,y,z,g):
    barrel('Palm', (s*x,y,z+.028),(s*(x+.008),y-.012,z-.015),.026,lip,0,g,12,.52)
    for j in (-1,0,1):
        a=(s*(x+j*.014),y-.01,z-.01)
        b=(s*(x+j*.018),y-.024,z-.045+(abs(j)*.004))
        c=(s*(x+j*.016),y-.042,z-.057+(abs(j)*.005))
        barrel('Finger knuckle',a,b,.008,lip,1,g,8)
        tube('Curled fingertip',b,c,.008,.004,1,g)
    barrel('Opposing thumb',(s*(x-.022),y-.006,z+.006),(s*(x-.034),y-.039,z-.018),.009,lip,1,g,8)

def biped(i):
    bird=i==0
    stack('Pelvic cradle',[(0,.012,.448,.054,.054),(0,0,.462,.077,.067),(0,-.005,.506,.081,.069),(0,0,.545,.060,.050)],p=.66)
    barrel('Flexible waist',(0,0,.528),(0,.012,.638),.056,[(0,.92),(.19,1),(.23,.85),(.43,.94),(.48,.83),(.70,.94),(.75,.86),(1,.88)],1)
    if bird:
        stack('Tapered flight cuirass',[(0,-.021,.603,.046,.060),(0,-.025,.622,.082,.083),(0,-.017,.687,.126,.096),(0,.006,.772,.157,.108),(0,.015,.817,.125,.089),(0,.009,.841,.064,.06)],n=24)
        for s in (-1,1):
            stack('Split keel',[(s*.018,-.083,.612,.014,.015),(s*.036,-.099,.671,.032,.024),(s*.047,-.105,.751,.041,.026),(s*.043,-.09,.807,.039,.022),(s*.034,-.061,.843,.018,.012)],n=12)
        barrel('Articulated neck',(0,.015,.813),(0,.002,.907),.040,lip,1)
        skin('Chin fairing',[(0,.057,.917,.039,.018),(0,.024,.915,.069,.030),(0,-.047,.905,.062,.025),(0,-.089,.9,.040,.012),(0,-.102,.9,.024,.005)],0,n=16,axis=(0,-1,0))
        skin('Swept visor',[(0,.032,.934,.060,.017),(0,-.026,.929,.078,.026),(0,-.081,.922,.060,.022),(0,-.111,.918,.036,.016),(0,-.123,.92,.014,.007)],1,n=20,axis=(0,-1,0))
        skin('Optic lens',[(0,-.067,.927,.067,.014),(0,-.095,.925,.048,.015),(0,-.117,.923,.036,.011),(0,-.127,.923,.011,.005)],3,n=16,axis=(0,-1,0))
        skin('Overhanging beak',[(0,.071,.954,.034,.005),(0,.045,.96,.066,.014),(0,.006,.959,.082,.024),(0,-.045,.952,.086,.018),(0,-.099,.942,.065,.010),(0,-.141,.932,.026,.005),(0,-.154,.927,.004,.002)],0,n=20,axis=(0,-1,0))
    else:
        stack('Cast thorax',[(0,0,.611,.089,.077),(0,-.004,.629,.109,.093),(0,-.004,.699,.139,.104),(0,.006,.775,.154,.103),(0,.013,.81,.134,.09),(0,.006,.827,.084,.068)],p=.65)
        stack('Raised bib',[(0,-.096,.674,.057,.013),(0,-.102,.688,.074,.018),(0,-.104,.751,.089,.021),(0,-.088,.802,.091,.022),(0,-.069,.817,.064,.012)],p=.44)
        barrel('Gimbal neck',(0,0,.812),(0,-.006,.881),.04,lip,1)
        stack('Camera housing',[(0,-.011,.867,.051,.048),(0,-.012,.878,.068,.062),(0,-.013,.901,.080,.073),(0,-.01,.955,.081,.071),(0,-.001,.976,.067,.059),(0,0,.984,.046,.045)],p=.44)
        barrel('Monitor bezel',(0,-.075,.93),(0,-.091,.93),.062,lip,0,n=20,p=.32,aspect=.55)
        barrel('Recessed face',(0,-.090,.93),(0,-.094,.93),.055,lip,1,p=.30,aspect=.47)
        barrel('Monocular optic',(0,-.094,.93),(0,-.102,.93),.022,lip,3,n=20)
        for s in (-1,1):pin('Temple',s,.074,-.008,.923,.032,width=.006)
    for s in (-1,1):
        g='arm' if s<0 else 'elbowR'
        upper='shoulderL' if s<0 else 'shoulderR'
        pin('Shoulder',s,.172,.006,.768,.051,width=.032)
        if bird:
            skin('Swept shoulder vane',[(s*.127,-.052,.748,.024,.009),(s*.147,-.043,.762,.064,.022),(s*.177,-.024,.782,.095,.037),(s*.215,-.006,.799,.106,.045),(s*.250,.013,.814,.100,.049),(s*.281,.028,.825,.079,.043),(s*.302,.041,.83,.049,.028),(s*.309,.05,.834,.025,.013)],0,n=20,axis=(s,0,0))
            barrel('Collar blade',(s*.113,-.067,.81),(s*.060,-.013,.878),.034,armor,0,n=12,aspect=.5)
        else:
            stack('Epaulet',[(s*.191,-.01,.725,.045,.061),(s*.191,-.007,.734,.057,.073),(s*.192,.004,.791,.059,.065),(s*.19,.009,.817,.046,.054),(s*.188,.008,.824,.032,.042)],p=.49)
            barrel('Shoulder slot',(s*.194,-.064,.791),(s*.194,-.070,.791),.026,lip,1,n=12,p=.4,aspect=.28)
        elbow=(s*.245,-.001,.632);wrist=(s*.292,-.050,.502)
        barrel('Upper arm',(s*.202,0,.744),elbow,.037,armor,0,upper,n=16)
        pin('Elbow',s,.245,-.001,.631,.037,g,width=.032)
        barrel('Forearm cuff',elbow,wrist,.061 if bird else .045,armor,0,g,n=20,p=.86)
        barrel('Wrist',wrist,(s*.299,-.056,.481),.027,lip,1,g,12)
        hand(s,.303,-.056,.467,g)

def legs(i):
    bird=i==3
    for s in (-1,1):
        g='legL' if s<0 else 'legR'
        first=len(cur.objects)
        hip=(s*.099,0,.478);knee=(s*(.143 if bird else .098),-.066 if bird else -.016,.306 if bird else .287)
        hock=(s*.163,.081,.193);ankle=(s*(.182 if bird else .106),.005,.078)
        pin('Hip',s,.096,0,.478,.046,g,width=.032)
        barrel('Femoral frame',Vector(hip).lerp(Vector(knee),.15),knee,.045,armor,1,g,n=16)
        barrel('Thigh fairing',(hip[0],-.026,.45),(knee[0],knee[1]-.025,knee[2]+.034),.046,armor,0,g,n=20,p=.67,aspect=.7)
        pin('Patellar hinge',s,abs(knee[0]),knee[1],knee[2],.041,g,width=.039)
        g='knee'+g[-1]
        if bird:
            barrel('Reversed tibia',knee,hock,.040,armor,1,g,p=.65,aspect=.79)
            pin('Hock',s,.163,.081,.193,.029,g,width=.026)
            barrel('Rear spur',hock,(s*.168,.128,.273),.024,[(0,.78),(.22,1),(.76,.46),(1,.1)],1,g,10,aspect=.65)
            barrel('Tarsus',hock,ankle,.026,lip,1,g,p=.52)
            g='foot'+g[-1]
            for j in (-1,0,1,2):
                y=.105 if j==2 else -.14+abs(j)*.03
                dx=0 if j==2 else j*.059
                b=(ankle[0]+dx*.6,y*.60,.026);c=(ankle[0]+dx,y,.010)
                barrel('Splayed digit',ankle,b,.021,armor,1,g,10)
                barrel('Claw',b,c,.018,[(0,.7),(.18,1),(.68,.62),(1,.08)],1,g,10,aspect=.7)
        else:
            barrel('Calf shell',(knee[0],.004,.25),(ankle[0],.016,.097),.045,[(0,.81),(.13,1),(.68,.84),(1,1.03)],0,g,20,.68)
            g='foot'+g[-1]
            stack('Ankle gaiter',[(ankle[0],0,.052,.056,.071),(ankle[0],0,.067,.062,.071),(ankle[0],.003,.102,.052,.056),(ankle[0],.008,.114,.043,.048)],0,g,p=.54)
            for z,h,w,d,m in [(.012,.017,.057,.099,1),(.025,.051,.054,.095,0)]:
                stack('Sole' if m else 'Toe box',[(ankle[0],-.035,z-h*.25,w*.92,d*.95),(ankle[0],-.035,z,w,d),(ankle[0],-.029,z+h*.52,w*.94,d*.90),(ankle[0],-.01,z+h,w*.7,d*.62)],m,g,16,.40)
        pin('Ankle pivot',s,abs(ankle[0]),ankle[1],ankle[2],.027,g,width=.027)
        if bird:
            for ob in list(cur.objects)[first:]:
                for v in ob.data.vertices:
                    v.co.y+=s*.056*max(0,1-v.co.z/.46)
                ob.data.update()

def bastion():
    # A continuous wedge from the chin to the rear deck; no humanoid neck or waist.
    stack('Monocoque',[(0,-.035,.421,.123,.146),(0,-.049,.452,.157,.160),(0,-.038,.515,.178,.182),(0,-.011,.675,.174,.192),(0,.005,.736,.151,.166),(0,.018,.765,.104,.128)],n=24,p=.45)
    stack('Sloped glacis',[(0,-.182,.45,.066,.016),(0,-.207,.48,.092,.023),(0,-.207,.522,.095,.026),(0,-.191,.669,.114,.041),(0,-.161,.724,.103,.043),(0,-.13,.741,.076,.027)],n=20,p=.4)
    for name,y,z,r,m in [('Socket',-.233,.607,.057,1),('Focus ring',-.242,.607,.045,2),('Central lens',-.248,.608,.036,3)]:
        barrel(name,(0,y+.019,z),(0,y,z),r,lip,m,n=24)
    stack('Observation dome',[(0,.027,.758,.054,.054),(0,.028,.777,.053,.052),(0,.028,.794,.049,.047),(0,.029,.811,.028,.030),(0,.028,.816,.009,.010)],1,p=1)
    stack('Lower transmission',[(0,-.02,.295,.119,.128),(0,-.021,.315,.141,.147),(0,-.031,.424,.140,.146),(0,-.03,.452,.122,.138)],1,n=16,p=.42)
    stack('Chin skid',[(0,-.140,.318,.087,.024),(0,-.161,.336,.10,.030),(0,-.167,.394,.107,.022)],0,n=12,p=.46)
    stack('Chin seam',[(0,-.192,.474,.073,.016),(0,-.203,.485,.093,.025),(0,-.200,.492,.090,.024)],1,n=12,p=.45)
    for s in (-1,1):
        # Recessed diagonal joint between the nose shell and lower side armour.
        upper='shoulderL' if s<0 else 'shoulderR'
        lower='arm' if s<0 else 'elbowR'
        rail=[(s*.080,-.219,.482,.004,.003),(s*.101,-.211,.487,.006,.004),(s*.148,-.172,.513,.006,.004),(s*.177,-.103,.550,.003,.002)]
        skin('Chine reveal',rail,1,n=8)
        pin('Boom trunnion',s,.173,-.044,.60,.056,width=.030)
        barrel('Shoulder boom',(s*.205,-.046,.608),(s*.282,.005,.688),.040,lip,0,upper,n=16,p=.40,aspect=.70)
        pin('Elevator pivot',s,.278,.005,.687,.030,upper,width=.025)
        barrel('Elevator',(s*.280,.005,.692),(s*.305,-.024,.742),.024,lip,1,lower)
        for j in range(3):
            stack('Deck louvre',[(s*(.078+j*.019),.062,.748,.006,.047),(s*(.078+j*.019),.062,.765,.007,.046)],1,n=8,p=.36)
        barrel('Rear clasp',(s*.124,.165,.499),(s*.124,.173,.459),.015,lip,2,n=10,p=.48)

def tracks():
    for s in (-1,1):
        g='legL' if s<0 else 'legR';cx=s*.155;rr=.113;half=.118;zc=.132
        # Closed obround belt, with an open centre and true inner walls.
        path=[]
        for sign in (1,-1):
            for k in range(13):
                ang=(-pi/2 if sign==1 else pi/2)+k*pi/12
                path.append((sign*half,ang))
        verts=[(cx+x,y+r*cos(a),zc+r*sin(a)) for x,r in [(-.074,rr),(.074,rr),(.074,rr-.017),(-.074,rr-.017)] for y,a in path]
        n=len(path)
        fs=[(j*n+k,((j+1)%4)*n+k,((j+1)%4)*n+(k+1)%n,j*n+(k+1)%n) for j in range(4) for k in range(n)]
        mesh('Continuous belt',verts,[tuple(reversed(f)) for f in fs],1,g)
        for y in (-half,half):
            barrel('Road wheel',(cx-.063,y,zc),(cx+.063,y,zc),rr*.88,lip,1,g,24)
            barrel('Wheel rim',(cx+s*.06,y,zc),(cx+s*.074,y,zc),rr*.70,lip,1,g,20)
            barrel('Axle boss',(cx+s*.073,y,zc),(cx+s*.079,y,zc),rr*.29,lip,2,g,16)
        for k in range(30):
            t=k*(4*half+2*pi*rr)/30
            if t<2*half:y=-half+t;z=zc+rr;ang=0
            elif t<2*half+pi*rr:
                ang=-(t-2*half)/rr;y=half-rr*sin(ang);z=zc+rr*cos(ang)
            elif t<4*half+pi*rr:y=half-(t-2*half-pi*rr);z=zc-rr;ang=-pi
            else:
                ang=-pi-(t-4*half-pi*rr)/rr;y=-half-rr*sin(ang);z=zc+rr*cos(ang)
            normal=Vector((0,-sin(ang),cos(ang)));p=Vector((cx,y,z))
            barrel('Tread shoe',p-normal*.002,p+normal*.007,.077,[(0,.96),(.62,1),(1,.92)],1,g,8,.32,.27)
        stack('Outboard guard',[(cx+s*.066,0,.144,.012,.088),(cx+s*.072,0,.155,.016,.109),(cx+s*.070,0,.225,.017,.135),(cx+s*.063,0,.235,.012,.128)],0,g,n=12,p=.42)
        for y in (-.097,.097):pin('Guard fixing',s,.236,y,.208,.009,g,width=.003)
        shell('Axle bridge',s*.076,0,.239,.16,.23,.13,1,g)

def beam_cannon():
    g='arm';x=-.363;h=.566
    shell('Forearm mount',-.317,-.058,.557,.103,.181,.084,1,g)
    skin('Cast receiver',[(x,.096,h,.039,.044),(x,.069,h,.065,.069),
         (x,-.072,h,.074,.077),(x,-.178,h,.065,.065),(x,-.248,h,.041,.046)],0,g,8,.37,False,(0,-1,0))
    shell('Receiver spine',x,-.024,.639,.089,.198,.044,2,g,taper=.72)
    skin('Emitter body',[(x,-.13,h,.050,.051),(x,-.197,h,.063,.057),
         (x,-.328,h,.063,.057),(x,-.369,h,.074,.068)],1,g,8,.48,False,(0,-1,0))
    for side in (-1,1):
        sx=x+side*.064
        skin('Side shroud',[(sx,-.109,h+.009,.017,.038),(sx,-.15,h+.006,.029,.051),
             (sx,-.286,h,.022,.039),(sx,-.371,h,.013,.024)],0,g,8,.40,False,(0,-1,0))
    # The face has a broad polygonal opening and a stepped recess.
    outline=[(-.67,1.),(.67,1.),(1.,.62),(1.,-.62),(.67,-1.),(-.67,-1.),(-1.,-.62),(-1.,.62)]
    rings=[(-.337,.058,.056),(-.369,.080,.072),(-.423,.080,.072),(-.445,.069,.063),
           (-.445,.051,.043),(-.401,.041,.033),(-.377,.037,.030)]
    vertices=[(x+w*u,y,h+k*v) for y,w,k in rings for u,v in outline]
    faces=[tuple(reversed(range(8)))]+[(j*8+k,j*8+(k+1)%8,(j+1)*8+(k+1)%8,(j+1)*8+k)
          for j in range(len(rings)-1) for k in range(8)]
    collar=mesh('Recessed field collar',vertices,[tuple(reversed(f)) for f in faces],1,g)
    collar.data.materials.append(mats[2])
    uv=collar.data.uv_layers.active.data
    for face in list(collar.data.polygons)[17:33]:
        face.material_index=1
        for j in face.loop_indices:
            u,v=uv[j].uv;uv[j].uv=(u-.5,v-.5)
    tube('Focus lens',(x,-.371,h),(x,-.386,h),.030,.034,3,g,8)

def equipment(slot,i):
    if slot==3 and i==3:
        beam_cannon()
    elif slot==3 and i==2:
        barrel('Wrist disc',(-.295,-.059,.559),(-.323,-.078,.572),.041,lip,2,'arm',24)
        barrel('Disc bezel',(-.320,-.076,.571),(-.328,-.082,.575),.032,lip,2,'arm',20)
    elif slot==4 and i==1:
        skin('Canopy shoulder tip',[(.247,.013,.814,.101,.050),(.263,.020,.820,.095,.047),(.282,.029,.827,.080,.044),(.303,.042,.832,.049,.028),(.312,.051,.835,.024,.013)],3,n=20,axis=(1,0,0))
    elif slot==4 and i==2:
        barrel('Oval buckler',(.252,0,.593),(.296,0,.592),.075,[(0,.83),(.27,1),(.70,.94),(1,.63)],0,'elbowR',n=24,aspect=1.22)
    elif slot==3 and i==5:
        barrel('Cluster pod',(-.304,.03,.765),(-.304,-.084,.774),.076,lip,0,'pod',20,.33,.72)
        barrel('Perforated fascia',(-.304,-.082,.774),(-.304,-.091,.775),.067,lip,1,'pod',16,.35,.72)
        for dx,dz in [(-1,-1),(0,-1),(1,-1),(-.5,0),(.5,0),(-1,1),(0,1),(1,1)]:
            x=-.304+dx*.040;z=.775+dz*.029
            barrel('Cluster lens',(x,-.092,z),(x,-.098,z),.009,lip,3,'pod',12)
    else:
        barrel('Pan camera',(.303,.043,.762),(.303,-.072,.801),.045,lip,0,n=20,p=.58)
        barrel('Camera recess',(.303,-.071,.801),(.303,-.078,.803),.035,lip,1,p=.58)
        barrel('Camera glass',(.303,-.077,.803),(.303,-.084,.805),.022,lip,3)

def hero(slot,i):
    if slot==0 and i in (0,2):biped(i)
    elif slot==0 and i==5:bastion()
    elif slot==1 and i in (2,3):legs(i)
    elif slot==1 and i==4:tracks()
    elif slot==2 and i==1:
        for s in (-1,1):
            barrel('Scapular intake',(s*.091,.082,.762),(s*.143,.221,.689),.046,armor,0,n=18)
            barrel('Ventral exhaust',(s*.141,.213,.696),(s*.149,.252,.621),.034,[(0,.94),(.18,1),(.26,.81),(.55,.85),(.64,.97),(.78,.97),(1,.68)],1)
    elif slot==2 and i==2:
        stack('Dorsal cover',[(0,.082,.647,.082,.027),(0,.094,.666,.104,.027),(0,.098,.783,.115,.035),(0,.091,.801,.098,.028)],n=16,p=.51)
        for s in (-1,1):
            for j in range(4):
                barrel('Cooling slot',(s*.061,.129,.733+j*.011),(s*.061,.134,.733+j*.011),.035,lip,1,n=8,p=.45,aspect=.08)
    elif slot==2 and i==3:
        stack('Rear service hatch',[(0,.149,.456,.089,.023),(0,.167,.477,.121,.028),(0,.178,.649,.123,.030),(0,.152,.703,.104,.028)],0,p=.53)
        barrel('Hatch recess',(0,.200,.61),(0,.210,.61),.057,lip,1,n=12,p=.46,aspect=.92)
    elif (slot,i) in [(3,2),(3,3),(3,5),(4,1),(4,2),(4,4)]:equipment(slot,i)
    else:return False
    return True
