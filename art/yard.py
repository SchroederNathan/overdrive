"""Range 07. A vertex-coloured, untextured environment for the Exact3 scene."""

import math
import random

import bpy
from mathutils import Vector

ink = "273744"
blue = "365362"
teal = "42717A"
pale = "8FABA8"
steel = "66828A"
white = "FFF4D9"
sand = "E7B783"
orange = "F4642F"
gold = "FFBB40"
tau = math.tau


def linear(color):
    def channel(byte):
        c = byte / 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    return [channel(c) for c in bytes.fromhex(color)] + [1]


class Batch:
    """Keep one object per landmark, with a material slot for each paint colour."""

    def __init__(self, name):
        self.name = name
        self.points = []
        self.faces = []
        self.slots = {}
        self.colors = []

    def face(self, color, points):
        start = len(self.points)
        self.points.extend(points)
        self.faces.append(tuple(range(start, len(self.points))))
        self.colors.append(self.slots.setdefault(color, len(self.slots)))

    def finish(self):
        mesh = bpy.data.meshes.new(self.name)
        mesh.from_pydata(self.points, [], self.faces)
        for key in self.slots:
            name = "Yard / " + key
            mat = bpy.data.materials.get(name) or bpy.data.materials.new(name)
            mat.diffuse_color = linear(key)
            mat["color"] = int(key, 16)
            mesh.materials.append(mat)
        mesh.polygons.foreach_set("material_index", self.colors)
        mesh.update()
        obj = bpy.data.objects.new(self.name, mesh)
        obj["line"] = 0.0
        bpy.context.collection.objects.link(obj)
        return obj

    def loft(self, color, start, end, cap=True):
        if cap:
            self.face(color, reversed(start))
            self.face(color, end)
        for i, (a, b) in enumerate(zip(start, end)):
            self.face(color, (start[i-1], a, b, end[i-1]))

    def box(self, color, x, y, z, width, depth, height, chamfer=0):
        a, b, c = width / 2, depth / 2, height / 2
        if chamfer:
            k = min(a * 0.95, b * 0.95, chamfer)
            plan = ((k-a, -b), (a-k, -b), (a, k-b), (a, b-k),
                    (a-k, b), (k-a, b), (-a, b-k), (-a, k-b))
        else:
            plan = ((-a, -b), (a, -b), (a, b), (-a, b))
        self.loft(color, *[[(x+i, y+j, h) for i, j in plan] for h in (z-c, z+c)])

    def plate(self, color, x, y, z, w, d, h, chamfer):
        a, b = w / 2, h / 2
        k = min(a * 0.95, b * 0.95, chamfer)
        cross = ((k-a, -b), (a-k, -b), (a, k-b), (a, b-k),
                 (a-k, b), (k-a, b), (-a, b-k), (-a, k-b))
        self.loft(color, *[[(x+i, f, z+j) for i, j in cross] for f in (y+d/2, y-d/2)])

    def rod(self, color, a, b, r, n=8):
        a, b = Vector(a), Vector(b)
        axis = (b - a).normalized()
        u = axis.orthogonal().normalized() * r
        v = axis.cross(u)
        offsets = [u * math.cos(tau*i/n) + v * math.sin(tau*i/n) for i in range(n)]
        self.loft(color, [a + o for o in offsets], [b + o for o in offsets])

    def floor(self, color, x, y, w, d, z=0.008):
        self.face(color, ((x-w/2, y-d/2, z), (x+w/2, y-d/2, z),
                          (x+w/2, y+d/2, z), (x-w/2, y+d/2, z)))

    def front(self, color, x, y, z, w, h):
        self.face(color, ((x-w/2, y, z-h/2), (x+w/2, y, z-h/2),
                          (x+w/2, y, z+h/2), (x-w/2, y, z+h/2)))

    def arc(self, color, x, y, z, r1, r2, start=0, end=tau, steps=40):
        def point(j, r):
            t = start + (end - start) * j / steps
            return (x + r * math.cos(t), y + r * math.sin(t), z)
        for j in range(steps):
            self.face(color, (point(j, r1), point(j, r2), point(j+1, r2), point(j+1, r1)))

    def wire(self, a, b, sag, r, color=ink, steps=18):
        p = Vector(a)
        for i in range(1, steps + 1):
            t = i / steps
            q = Vector(a).lerp(Vector(b), t)
            q.z -= sag * t * (1-t) * 4.0
            self.rod(color, p, q, r, n=5)
            p = q


def runway():
    m = Batch("Apron • lane markings")
    rng = random.Random(415)
    m.floor("D39F74", 0, 10, 120, 68, -0.08)
    m.floor(sand, 0, 17.6, 32, 24.96, 0)
    m.floor(ink, 0, .3, 32, 10.82, -.02)

    # Split each apron marking along the same shadow lines as the concrete below.
    # That preserves the painted stripes even where the canopy cuts across them.
    def deck(color, x, y, w, d, z=.008):
        points = [(x-w/2,y-d/2,z), (x+w/2,y-d/2,z), (x+w/2,y+d/2,z), (x-w/2,y+d/2,z)]
        dusk = bytes(round(k*f) for k,f in zip(bytes.fromhex(color), (.62,.74,.83))).hex().upper()
        for edge, shaded in [(-9.32,True), (-8.75,False), (-8.43,True), (-8.10,False), (-7.93,True)]:
            lit = []
            shadow = []
            for a, b in zip(points[-1:]+points, points):
                sa = a[0] - 1.94*a[1] - edge
                sb = b[0] - 1.94*b[1] - edge
                if sa*sb < 0:
                    k = sa/(sa-sb)
                    cross = (a[0]+k*(b[0]-a[0]), a[1]+k*(b[1]-a[1]), z)
                    lit.append(cross)
                    shadow.append(cross)
                if sb >= 0:
                    lit.append(b)
                if sb <= 0:
                    shadow.append(b)
            if len(shadow) >= 3:
                m.face(dusk if shaded else color, shadow)
            points = lit
            if not points:
                return
        if len(points) >= 3:
            m.face(color, points)

    for i in range(-6, 7):
        x = i * 2.42
        deck("788686" if i % 3 else "728182", x, 0, 2.397, 10.47, .001)
        for side in [-1, 1]:
            for j in [1.34, 3.16, 4.97]:
                deck("4C6064", x+side*1.08, j, .083, .097, .005)
                deck("CAD2BC", x+side*1.08, j+.025, .104, .027, .007)
        for j in [1.43, 3.26]:
            deck("4C6064", x, j, 2.394, .029, .005)
            deck("99AAA2", x, j-.02, 2.394, .014, .004)
        if abs(i) > 1:
            for j in [1.81, 3.69]:
                deck(blue, x, j, 1.064, .22, .004)
                for k in range(14):
                    deck(steel, x-.49+k*.075, j, .042, .24, .007)
    for y, d, color in ((5.23, .23, blue), (5.116, .024, pale),
                         (5.21, .092, ink), (5.38, .083, "C5A684"),
                         (4.68, .155, gold), (4.514, .04, "EDDFAE")):
        deck(color, 0, y, 26, d, .012 if color == ink else .008)
    for i in range(-23, 24):
        deck("A6BDB1", i*.53, 5.18, .043, .14, .018)
        if i % 6 == 0:
            deck("E6E8CE", i*.53, 4.33, .09, .29, .013)
    for s in [-1, 1]:
        deck(white, s*1.45, 1.99, .094, 4.9)
        m.floor("708083", s*2.70, 11.37, .047, 11.84)
        m.floor("F8EACE", s*2.80, 11.37, .084, 11.84)
        for i in range(13):
            w = .38 if i % 4 == 0 else .18
            m.floor("F3E1BB", s*(2.86+w/2), 6+i*.73, w, .066)
        for i in range(4):
            m.floor("F0D09A", s*1.8, 7.9+i*2, 2.5, .032)
    # Concentric paint marks in the sand sit below the hovering targets.
    for x, y in [(-4.6, 9), (0, 12), (4.3, 9.5)]:
        m.rod("AB805F", (x, y, -.03), (x, y, .012), 1.23, n=40)
        m.rod("CB976C", (x, y, .013), (x, y, .023), 1.18, n=40)
        m.arc("885D45", x, y, .026, .86, .92)
        for q in range(4):
            theta = q*tau/4
            m.arc(white, x, y, .027, .93, 1.09, theta+.08, theta+1.49, 10)
    for i in range(460):
        x, y = rng.uniform(-11, 11), rng.uniform(2, 17)
        w = rng.uniform(.012, .21) * (1.6 if y > 5.4 else .47)
        d = w * rng.uniform(.08, .45)
        if y < 5.4:
            deck(rng.choice(["758480", "88968A", "6B7976"]), x, y, w, d, .02)
        else:
            color = rng.choice(["CE956B", "F6C698", "EAB781", "BF8A65", "EFBF8A"])
            m.face(color, [(x, y, .017), (x+w, y+d*.2, .017), (x+w*.6, y+d, .017), (x-w*.27, y+d, .017)])
    m.finish()


def backstop():
    m = Batch("Backstop • blast baffles")
    rng = random.Random(2468)
    # The middle bank sits low, under the horizon. Keep the marks quiet behind the actors.
    m.box(ink, 0, 18, 1.62, 48, 1, 3.44)
    for i in range(-7, 8):
        x = i*3.16
        hue = ["597981", "5A7C82", "547780"][i % 3]
        m.plate(hue, x, 17.4, 1.64, 3.125, .32, 3.36, .16)
        m.front("486671", x, 17.22, .54, 3.125, 1.07)
        m.front("789490", x, 17.205, 1.105, 3.125, .07)
        m.front(blue, x, 17.225, 3.072, 3.12, .46)
        m.box(pale, x, 17.3, 3.34, 3.1, .49, .15)
        m.front("A5B3A3", x, 17.214, 2.74, 3.12, .117)
        m.box("344E5C", x, 17.2, .19, 3.16, .69, .43, .08)
        for j in [-1, 1]:
            m.front(pale, x+j*1.38, 17.214, 2.57, .096, .12)
            m.front(blue, x+j*1.38, 17.214, 1.37, .096, .12)
        for j in range(7):
            dx, z = x + rng.uniform(-1.04, 1.04), rng.uniform(1.25, 2.61)
            w = rng.uniform(.04, .16)
            m.face("668489", [(dx-w,17.221,z),(dx,17.221,z-.021),(dx+w,17.221,z+.054)])
        m.front("415E69", x, 17.182, .573, 3.12, .34)
        for j in [-1, 1]:
            m.front("879E9E", x+j*1.45, 17.19, 1.077, .128, .046)
            m.front("526E77", x+j*1.45, 17.19, .921, .128, .26)
        if i % 3 != 0:
            m.front("3E5B67", x-1.36, 17.186, 1.62, .29, 2.46)
            m.box(ink, x-1.58, 17.1, 1.75, .17, .35, 3.6)
            m.box(steel, x-1.58, 16.9, 1.72, .09, .066, 3.6)
            m.box(orange, x-1.58, 16.93, 2.94, .185, .212, .35)
    m.floor("A8795F", 0, 16.52, 44, 1.0, .03)
    for s in (-1, 1):
        x = s*13.9
        m.box(blue, x, 3.75, 1.62, .69, 27.5, 3.44)
        for i in range(-3, 6):
            y = i*3
            m.box(teal, x-s*.26, y, 1.59, .45, 2.91, 3.36, .08)
            m.box(pale, x-s*.28, y, 3.34, .5, 2.97, .15)
            m.box(ink, x-s*.48, y-1.45, 1.74, .37, .25, 3.61)
            m.box(gold, x-s*.51, y-1.45, 2.73, .385, .29, .35)
            m.box(steel, x-s*.49, y, 2.71, .05, 3, .1)
    m.finish()


def fan(m, x, y, z, w, h):
    m.plate(ink, x, y, z, w, .13, h, .07)
    for i in range(6):
        m.box(steel, x, y-.10, z + h*(i-2.42)*.14, w-.12, .10, h*.071)


def stripes(m, x, y, z, w, h, n, color):
    for i in range(n):
        a = x - w/2 + i*w/n
        b = a + w/n*.53
        m.face(color, [(a,y,z-h/2), (b,y,z-h/2), (b+h*.63,y,z+h/2), (a+h*.63,y,z+h/2)])


def balustrade(m, x, y, z, width):
    for i in range(6):
        m.box(ink, x-width/2+width*i/5, y, z+.42, .065, .09, .84)
    for h, c in [(.41, blue), (.85, orange)]:
        m.box(c, x, y, z+h, width+.06, .085, .076)


def relay(m, x, y, z, length):
    m.box(blue, x, y, z+.52, .35, .31, 1.08)
    m.rod(ink, (x, y, z+.95), (x, y, z+length), .062)
    m.rod(ink, (x, y, z+length-.2), (x, y, z+length+.88), .019)
    for off in (.26, .83):
        m.box(steel, x, y, z+length-off, .78, .052, .066)
    m.box(orange, x, y, z+length-.48, .14, .14, .34)
    m.box(white, x+.34, y, z+length-.47, .14, .13, 1.23)


def number(m, x, y, z, scale):
    """Hand-painted stencilled numerals on the control block."""
    def draw(c, pts, off):
        m.face(c, [(x+scale*(i+.055*j)+off, y+off*.3, z+scale*j-off) for i, j in pts])
    zero = [(-.66, .10), (-.56, 0), (-.18, 0), (-.07, .10),
            (-.07,.89), (-.18,1), (-.56,1), (-.66,.89)]
    inside = [(-.46,.22), (-.43,.19), (-.30,.19), (-.27,.22),
              (-.27,.78), (-.30,.81), (-.43,.81), (-.46,.78)]
    for off, c in [(.048, "AD452C"), (0, white)]:
        for i in range(8):
            draw(c, (zero[i-1], zero[i], inside[i], inside[i-1]), off)
        draw(c, [(.02,.81), (.61,.81), (.61,1), (.02,1)], off)
        draw(c, [(.06,0), (.285,0), (.61,.81), (.38,.81)], off)


def tower():
    m = Batch("Control • 07")
    x, y = -8.06, 14.95
    m.box("C3A184", x, y+1.55, 3.36, 5.45, 3.1, 6.9, .23)
    m.box(ink, x, y, 1.77, 5.3, .13, 3.58)
    for i in range(13):
        m.box("466573", x, y-.09, .12+i*.248, 4.77, .12, .231)
    m.front(steel, x, y-.156, .87, 4.77, .15)
    m.front("3A4F57", x, y-.171, 3.13, 4.77, .7)
    for side in [-1, 1]:
        x1 = x+side*2.57
        m.box("EFE2C2", x1, y-.23, 1.62, .44, .4, 3.6, .052)
        m.box("495660", x1, y-.19, .38, .53, .59, .86, .07)
        m.box(orange, x1, y-.22, 2.67, .45, .46, .53)
    m.box(ink, x, y-.27, 3.46, 5.94, 1.18, .27, .085)
    m.box("F3EAD2", x, y-.31, 3.63, 6.07, 1.23, .2, .13)
    m.box("E9D1A6", x, y+1.2, 5.2, 5.55, 3.28, 2.94, .27)
    m.plate("EE602D", x+.77, y-.47, 5.2, 3.6, .23, 2.79, .075)
    number(m, x+.72, y-.62, 4.16, 2.075)
    m.plate("DAD0B8", x-1.84, y-.46, 5.19, 1.56, .18, 2.8, .04)
    fan(m, x-1.83, y-.59, 5.46, 1.23, 1.24)
    stripes(m, x-1.94, y-.57, 4.37, .99, .27, 4, "474F50")
    m.front("AC482C", x+.71, y-.59, 6.46, 3.54, .2)
    m.front("B6AA92", x-1.85, y-.57, 6.46, 1.56, .2)
    for u in (-2.50, -1.21, -.90, 2.445):
        for v in (3.95, 6.458):
            m.front("704835", x+u, y-.627, v, .071, .062)
            m.front("E8B789", x+u, y-.631, v+.022, .063, .018)
    for u, v, w in [(-.87, 4.85, .31), (-.84, 4.92, .19), (.88, 4.06, .19), (2.13,5.79,.28), (2.22,5.72,.19)]:
        m.face("FF9C60", [(x+u,y-.637,v), (x+u+w,y-.637,v+.045), (x+u+.069,y-.637,v+.041)])
    m.front("F58B50", x+.77, y-.601, 3.851, 3.33, .041)
    m.box(ink, x, y+1.22, 6.77, 5.91, 3.92, .23, .29)
    m.box("F5D3A2", x, y+1.22, 6.94, 5.94, 4.02, .14, .27)
    balustrade(m, x+1.05, y+.35, 7.01, 3.3)
    m.box(steel, x-1.46, y+1.44, 7.36, 1.82, 1.42, .69, .09)
    fan(m, x-1.46, y+.72, 7.36, 1.5, .54)
    relay(m, x+1, y+1.47, 7.01, 3.2)
    for off, c in [(-2.12, orange), (-2.42, ink)]:
        m.rod(c, (x+off,y+2,7), (x+off,y+2,9.1), .118)
        m.rod(white, (x+off,y+2,9.1), (x+off,y+2,9.27), .14)
    m.floor("A57858", x, y-.43, 5.63, 1.16, .033)
    m.face("AC7657", [(x+2.2,y-.68,.031), (x+7.13,y+2.43,.031),
                      (x+7.13,y+3,.031), (x+2.2,y+3,.031)])
    m.finish()


def windsock(m, x, y, z):
    m.rod(ink, (x, y, z), (x, y, z+3.19), .043)
    m.rod(orange, (x, y, z), (x, y, z+.94), .103)
    for h in [2.26, 2.68, 3.1]:
        m.rod("EEE2CC", (x+.49,y,z+h), (x,y,z+2.71), .016, 4)
    m.rod(orange, (x, y, z+3.16), (x, y, z+3.24), .078)
    prev = None
    for i, height in enumerate([0, .053, -.03, -.23, -.32, -.27, -.27, -.24]):
        r = .42 - i*.035
        cx, cy, cz = x+.5+i*.414, y+.23*math.sin(i), z+2.69+height
        ring = [(cx, cy+r*math.cos(j*tau/10), cz+r*math.sin(j*tau/10)) for j in range(10)]
        if prev:
            m.loft(white if i%2 == 0 else "F44A1E", prev, ring, False)
        prev = ring


def station():
    m = Batch("Weather station")
    x, y = 9.47, 15.84
    m.box("A08877", x, y+1.42, 2.27, 7.42, 4.19, 4.76, .35)
    m.box("F4E0BB", x, y-.27, 1.72, 7.55, 1.36, 3.53, .21)
    m.box("58676A", x, y-.29, .33, 7.62, 1.42, .76, .14)
    m.box("4C606B", x, y-.31, 3.35, 7.65, 1.45, .63, .24)
    m.plate(teal, x, y-.99, 1.75, 6.96, .27, 2.89, .22)
    m.front("62918D", x, y-1.14, 2.80, 6.82, .11)
    for i in range(9):
        dx = x+(i-4)*.79
        m.box(blue, dx, y-1.12, 1.71, .036, .065, 2.17)
    m.box(blue, x, y-1.21, .32, 7.14, .47, .48, .12)
    m.front(blue, x, y-1.139, 2.98, 6.79, .22)
    # Window lintel, smoky turquoise panes and slanting reflections.
    m.box(ink, x, y, 4.23, 7.4, 1.83, 1.67, .32)
    for i in range(5):
        dx = x + (i-2)*1.316
        m.plate("344952", dx, y-.92, 4.27, 1.278, .109, 1.28, .05)
        m.front("45858D", dx, y-.983, 4.16, 1.15, .87)
        m.front("6DB7B1", dx, y-.992, 3.87, 1.15, .27)
        for j, w in [(-.54,.222), (-.26,.071)]:
            a, b = dx+j, dx+j+w
            m.face("87C5BE", [(a,y-1.0,3.73),(b,y-1.0,3.73),(b+.5,y-1.0,4.59),(a+.5,y-1.0,4.59)])
    m.box("F7E4C2", x, y+.87, 3.51, 8.1, 4.51, .28, .26)
    m.box("C24D29", x, y+.87, 3.66, 8.17, 4.59, .11, .26)
    m.box(ink, x, y+.87, 5.01, 8.16, 4.58, .19, .27)
    m.box(orange, x, y+.87, 5.25, 8.19, 4.75, .35, .3)
    m.box("FFD2A0", x, y+.87, 5.44, 8.19, 4.75, .061, .3)
    m.plate("DCCAA9", x+2.56, y-.87, 4.22, 1.87, .53, 1.27, .07)
    fan(m, x+2.56, y-1.15, 4.22, 1.63, .94)
    for i in range(2):
        m.box(blue, x+1+i, y, 5.94, .79, .96, .96, .086)
        m.box(pale, x+1+i, y, 6.44, .85, 1.00, .11, .079)
    windsock(m, x-3.12, y+.38, 5.49)
    balustrade(m, x+1, y-.71, 5.47, 5.04)
    relay(m, x+2.2, y+1, 5.46, 3.14)
    m.floor("A4765D", x, y-1.48, 7.65, .62, .029)
    m.finish()


def powerlines():
    m = Batch("Power • bundled cables")
    for x, y, h in [(-6.4, 16.85, 8.64), (5.17, 16.92, 6.03),
                    (-14.12, 6.17, 7.68), (14.48, 8.61, 9.17)]:
        m.rod(ink, (x,y,0), (x,y,h), .109)
        m.rod(blue, (x,y,0), (x,y,3.51), .157)
        m.rod(steel, (x,y,4.45), (x,y,5.49), .122)
        m.box(ink, x, y, h-.18, 1.36, .14, .131)
        m.box(blue, x, y, h-.54, .78, .14, .078)
        for side in [-1, 1]:
            m.box(orange, x+side*.46, y, h-.076, .118, .156, .22)
    # A shallow arc behind the range wall keeps the camera centre unobstructed.
    for i in range(2):
        m.wire((-6.4-i*.1, 16.85, 8.60-i*.18), (-14.12, 6.17, 7.68-i*.2), .81+.22*i, .039-i*.006)
        m.wire((5.17, 16.92, 5.93-i*.15), (14.48, 8.61, 9.17-i*.17), .40+i*.16, .03)
    for sag, offset in [(1.45,0), (1.91,.5)]:
        m.wire((-6.4+offset,16.85,8.5), (5.17+offset,16.92,5.95), sag, .023)
    m.finish()


def cliffs():
    rng = random.Random(8017)
    m = Batch("Red Valley • sandstone escarpment")

    def spire(x, y, w, d, h, far):
        n = rng.randrange(7, 11)
        phase = rng.uniform(0, tau)
        ring = []
        for i in range(n):
            t = phase + i*tau/n
            r = rng.uniform(.81, 1.08)
            ring.append((r*w*math.cos(t), r*d*math.sin(t), rng.uniform(-.25,.25)))
        slope = rng.uniform(-.36,.36)
        base, stem, pale_layer, band, cap, top = (
            ("AD6E5E", "B57261", "CC8973", "BF7B67", "DA9171", "E09572") if far else
            ("B4593D", "CE6A42", "EA8E56", "BE5E3B", "EB8952", "FFAF69")
        )
        desc = [(0,1.72,base), (.35,1.04,base), (.43,1.05,band), (.46,.959,pale_layer),
                (.62,.90,stem), (.65,.931,pale_layer), (.84,.909,stem),
                (.91,.831,band), (.94,.969,band), (.98,.967,cap), (1,.904,top)]
        prev = None
        for f, s, color in desc:
            pts = [(x+a*s+slope*f, y+b*s, f*h+v) for a,b,v in ring]
            if prev:
                m.loft(color, prev, pts, False)
            prev = pts
        m.face(top, pts)

    # The skyline leaves room for sky between the two tallest formations.
    for x,y,w,d,h in [
        (-41,39,12,8,18), (-23,43,7,8,15), (-10,49,11,6,10), (-2,50,4,6,8.6),
        (6,51,6,7,10), (17,44,6,6,12), (26,42,7,7,11.3), (41,40,13,9,14),
    ]:
        spire(x,y,w,d,h,True)
        spire(x+w*.66,y-3,w*.42,d*.42,h*.94,True)
    for x,y,w,d,h in [
        (-31,11,7,9,11),(-22,17,6,7,12),(-26,24,7,6,11),(-17,26,4,6,10),
        (-10.3,31,3.46,4.56,12.24),(-9,31,2.36,5,10.2),(-6.15,31,1.84,3.16,8.14),
        (-4,29,4.23,4,5.57), (1,31,6,6,5.38), (7.2,29,4.74,4.7,8.23),
        (10.72,28,3.61,4.58,9.90), (14.63,25,2.95,3.41,7.16), (19,26,4.73,5.02,8.88),
        (24,22,6.26,5,12.59), (27,14,5,8,10.90), (26,7,6,4.5,12.45),
    ]:
        spire(x,y,w,d,h,False)
        for i in range(3):
            dx = x+(i-1)*w*.7
            spire(dx, y-d*.76, w*rng.uniform(.21,.54), d*.41, h*rng.uniform(.51,.94), False)
    # Continue around the depot after drawing the original, seeded skyline.
    for x, y, w, d, h in [
        (-29, -4, 7, 8, 12), (-27, -15, 6, 8, 9), (-22, -22, 7, 6, 13),
        (-14, -26, 5, 5, 10), (-7, -30, 6, 5, 8), (2, -34, 7, 5, 8.5),
        (9, -27, 4, 5, 11), (15, -23, 6, 6, 13), (24, -18, 5, 8, 10),
        (27, -7, 7, 7, 9.5),
    ]:
        spire(x, y, w, d, h, False)
        spire(x-w*.64, y+d*.31, w*.48, d*.6, h*.73, False)
    m.finish()


def barrier(m, x, y):
    # Chamfered crash blocks, with wrap-around top bands and deep fork pockets.
    m.face("9B7159", [(x-1.31,y-.4,.038), (x+1.31,y-.4,.038), (x+2.11,y+.16,.038),
                      (x+2.11,y+1.08,.038), (x-.53,y+1.08,.038), (x-1.31,y+.4,.038)])
    m.floor("775846", x, y-.11, 2.73, .96, .042)
    m.box(blue, x, y, .13, 2.61, .85, .28, .09)
    m.box("DFD1AE", x, y, .30, 2.65, .84, .22, .079)
    bottom = [(x+i*1.252, y+j*.37,.41) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    top = [(x+i*1.252, y+j*.23,.879) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    m.loft("D9BF96", bottom, top)
    m.box("FFEDD1", x, y, .913, 2.53, .5, .42, .048)
    m.box(orange, x, y, .939, 2.54, .51, .24, .049)
    stripes(m, x, y-.263, .939, 2.12, .24, 7, white)
    for side in [-1, 1]:
        m.front(ink, x+side*.73, y-.43, .089, .36, .172)
        m.box(steel, x+side*1.027, y, 1.129, .126, .203, .092)
        m.front(steel, x+side*1.074, y-.432, .3, .10, .083)


def crate(m, x, y, z, w, color):
    if z == 0:
        m.floor("AA7154", x+.29, y+.23, w*1.28, w*1.47, .034)
        m.floor("6F5144", x, y, w*1.07, w*1.13, .046)
    m.box(ink, x, y, z+w*.462, w, w, w*.92, w*.099)
    m.box(color, x, y, z+w*.442, w*1.017, w*1.018, w*.66, w*.087)
    m.box(color, x, y, z+w*.859, w*1.052, w*1.044, w*.118, w*.081)
    for k in [-1,1]:
        m.box(blue, x+k*w*.309, y, z+w*.482, w*.081, w*1.066, w*.95)
        m.box(blue, x, y+k*w*.309, z+w*.462, w*1.066, w*.081, w*.95)
        m.box(gold, x+k*w*.309, y-w*.533, z+w*.607, w*.107, w*.026, w*.13)
        m.box(steel, x+k*w*.309, y-w*.533, z+w*.314, w*.091, w*.015, w*.29)
    m.front(ink, x, y-w*.52, z+w*.435, w*.36, w*.092)
    for side in [-1,1]:
        m.box(ink, x+side*w*.53, y, z+w*.435, .022, w*.36, w*.092)
        m.box(pale, x+side*w*.535, y, z+w*.435, .026, w*.21, w*.039)
        m.front(pale, x+side*w*.309, y-w*.553, z+w*.34, w*.045, w*.104)
        m.front(ink, x+side*w*.309, y-w*.553, z+w*.873, w*.09, w*.083)
        m.front(steel, x+side*w*.309, y-w*.558, z+w*.871, w*.046, w*.036)
    m.front(white, x, y-w*.53, z+w*.435, w*.21, w*.039)


def set_dressing():
    m = Batch("Kits • cargo and baffles")
    for x, y in [(-5.78,6.88), (6.03,6.12), (-3.31,14.81), (5.78,13.41), (9.59,9.5), (-10.41,9.4)]:
        barrier(m, x, y)
    for x, y, w, color, stack in [(-6.21,8.39,1.32,steel,2), (-7.9,8.63,1.29,orange,1),
                                  (7.71,7.31,1.64,steel,2), (6.37,7.44,1.05,orange,1),
                                  (-5.68,14,1.43,teal,1), (5.45,14.95,1.22,orange,1)]:
        for i in range(stack):
            crate(m, x+i*.09, y, i*w*.961, w, color if not i else "DC9254")
    # Sun-bleached rock chips, gathered around the edges of the landing apron.
    rng = random.Random(280)
    for cx, cy, count in [(-4.63,6.79,9), (4.99,6.32,10), (-2.52,14.21,12),
                          (8.97,10.11,11), (11.,6.25,19), (-10.63,6.25,16),
                          (-7.9,10.86,16), (3.38,15.04,12)]:
        for i in range(count):
            x, y = cx + rng.uniform(-.91,.91), cy + rng.uniform(-.91,.91)
            r = rng.uniform(.02,.117)
            m.face("B47F59", [(x-r,y-r,.051),(x+1.89*r,y-.36*r,.051),
                              (x+2.07*r,y+.95*r,.051),(x-.6*r,y+.65*r,.051)])
            angle = rng.uniform(0, tau)
            base = [(x+r*math.cos(angle+k*tau/5),y+r*math.sin(angle+k*tau/5),.018) for k in range(5)]
            top = [(x+(p-x)*.74,y+(q-y)*.69,.054+r*rng.uniform(.16,.77)) for p,q,_ in base]
            m.loft("CA8F59", base, top, False)
            m.face("FBD29B", top)
    m.finish()


def depot():
    """Service entrance opposite the targets, built facing the local apron."""
    m = Batch("Depot • service bay")
    # The apron continues across a drainage trench to the loading doors.
    m.floor(ink, 0, 7.6, 28, 5.3, -.014)
    for i in range(-5, 6):
        x = i * 2.42
        m.floor("65797B" if i % 2 else "697D7E", x, 7.6, 2.397, 4.36, .001)
        m.floor(steel, x, 5.32, 2.38, .12)
        for j in range(12):
            m.floor(ink, x + (j-5.5)*.19, 5.32, .099, .09, .012)
        for y in (1.69, 3.61, 7.33):
            m.floor("50686B", x, y, 2.39, .029, .005)
            for side in (-1, 1):
                m.floor(blue, x+side*1.08, y-.16, .08, .09, .007)
    for s in (-1, 1):
        m.floor(white, s*1.45, 2.04, .094, 3.1)
        m.floor(white, s*1.12, 3.59, .75, .094)
        m.floor(gold, s*3.34, 6.99, .11, 2.94)
    m.floor(gold, 0, 4.66, 26, .14)
    for i in range(-19, 20):
        x = i*.63
        m.face("E4C48A", [(x-.19,4.82,.009),(x+.09,4.82,.009),
                          (x+.29,5.13,.009),(x+.01,5.13,.009)])

    m.box(blue, 0, 10, 1.61, 28, .98, 3.44)
    for i in range(-4, 5):
        x = i*3
        m.plate(teal, x, 9.5, 1.71, 2.94, .31, 3.34, .17)
        m.box(pale, x, 9.45, 3.37, 2.98, .46, .14)
        m.front(blue, x, 9.33, .51, 2.94, .97)
        m.front(pale, x, 9.32, 2.76, 2.93, .095)
        m.box(ink, x-1.5, 9.33, 1.73, .17, .33, 3.57)
    m.box("E6CB9E", 0, 10, 2.36, 11.7, 2.3, 4.84, .19)
    m.box(ink, 0, 9.8, 4.78, 12.06, 2.76, .26, .1)
    m.box(orange, 0, 9.78, 4.99, 12.1, 2.81, .19, .11)
    m.box("FFDBA3", 0, 9.78, 5.12, 12.11, 2.82, .08, .11)
    m.floor("435963", 0, 8.93, 11.85, 1.45, .019)
    m.plate(ink, 0, 8.8, 1.83, 6.41, .38, 3.75, .18)
    for i in range(14):
        m.box("4E6975" if i < 11 else "415962", 0, 8.59, .129+i*.249, 6.05, .1, .227)
    m.box(ink, 0, 8.5, 3.71, 7.22, 1.12, .23, .07)
    m.box(orange, 0, 8.47, 3.86, 7.28, 1.21, .081, .08)
    for s in (-1, 1):
        x = s*3.22
        m.box(steel, x, 8.56, 1.77, .34, .48, 3.56, .056)
        m.box(blue, x, 8.54, .31, .47, .59, .68, .06)
        m.box(gold, x, 8.54, 1.01, .36, .5, .29, .05)
        m.front("9DECE6", s*2.61, 7.925, 3.72, .77, .077)
        m.plate(ink, s*1.54, 8.53, 2.32, 2.57, .1, .58, .09)
        m.front(teal, s*1.54, 8.466, 2.32, 2.4, .38)
        m.front("78ACA7", s*1.54, 8.455, 2.21, 2.4, .15)
    m.plate(orange, -4.58, 8.82, 2.34, 1.98, .21, 2.54, .11)
    number(m, -4.58, 8.65, 1.76, 1.24)
    fan(m, 4.55, 8.78, 2.71, 1.94, 1.33)
    m.box(steel, 3.24, 9.81, 5.54, 2.96, 1.47, .76, .08)
    fan(m, 3.24, 9.07, 5.54, 2.68, .59)
    relay(m, -4.36, 9.93, 5.15, 2.18)
    for x, y, color in [(-8.14,7.74,steel), (-6.41,7.9,orange), (6.9,7.26,teal)]:
        crate(m, x, y, 0, 1.54, color)
    crate(m, -8.09, 7.73, 1.48, 1.54, teal)
    m.points = [(-x, -y, z) for x, y, z in m.points]
    m.finish()


def build():
    """Add the complete range to the active collection without changing existing objects."""
    runway()
    backstop()
    tower()
    station()
    powerlines()
    cliffs()
    set_dressing()
    depot()
