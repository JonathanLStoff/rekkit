"""shot.py IN.png OUT.jpg x0 y0 x1 y1 [WIDTH]: a crop (in fractions) small enough for the reader."""
import io,sys
from PIL import Image
im=Image.open(sys.argv[1]).convert('RGB');w,h=im.size
a=[float(v) for v in sys.argv[3:7]];im=im.crop((int(w*a[0]),int(h*a[1]),int(w*a[2]),int(h*a[3])))
W=int(sys.argv[7]) if len(sys.argv)>7 else 1000
im=im.resize((W,W*im.size[1]//im.size[0]),Image.LANCZOS)
for q in range(70,8,-3):
    b=io.BytesIO();im.save(b,'JPEG',quality=q)
    if b.getvalue().count(b'\n')<190 and b.getvalue().count(b'\r')<190: break
open(sys.argv[2],'wb').write(b.getvalue());print(q,len(b.getvalue()))
