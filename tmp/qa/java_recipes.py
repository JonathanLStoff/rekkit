"""Prints the recipe registrations of one decompiled class, one per line. Usage: java_recipes.py FILE.java"""
import re,sys
s=open(sys.argv[1]).read()
for m in re.finditer(r'\b(?:GameRegistry|CraftLib|FurnaceRecipes|wh\.a\(\))\.(add\w+|a)\(',s):
    i=m.end(); d=1
    while d: d+={'(':1,')':-1}.get(s[i],0); i+=1
    t=re.sub(r'\s+',' ',s[m.end():i-1]).strip().replace('RedPowerBase.','').replace('new Object[]','')
    line=s.count('\n',0,m.start())+1
    print(line,m[1].replace('add',''),t[:300])
