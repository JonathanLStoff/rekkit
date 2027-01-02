import sys
def load(path):
    v=[];vt=[];g=None;G={}
    for l in open(path):
        p=l.split()
        if not p: continue
        if p[0]=='v': v.append(tuple(map(float,p[1:4])))
        elif p[0] in('vt','vtc'): vt.append(tuple(map(float,p[1:])))
        elif p[0]=='g': g=p[1]
        elif p[0]=='f':
            G.setdefault(g,[]).append([(v[a-1],vt[b-1]) for a,b in (map(int,q.split('/')[:2]) for q in p[1:])])
    return G
if __name__=='__main__':
    for g,fs in load(sys.argv[1]).items():
        print('==',g,len(fs))
        for f in fs:
            print(' '.join('(%g,%g,%g|%g,%g|%s)'%(*[c*16 for c in p],t[0]*16*16,(1-t[1])*256,t[2] if len(t)>2 else '') for p,t in f))
