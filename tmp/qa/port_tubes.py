import re
H='mods/redpower_2/hooks/src/'
t=open('mods/redpower_2/native/tubes.rs').read()
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(a,t.count(a)); t=t.replace(a,b)
r("use super::rp2;\n","")
t=re.sub(r"use horizon_\w+::(item_model|nbt)::\w+;\n","",t)
t,n=re.subn(r"type Game<'a> = .*?type Face = [^\n]*\n","use crate::{Entity, Game};\nuse mod_api::{Compound as Nbt, Direction as Face, Tag};\n",t,flags=re.S); assert n==1
t,n=re.subn(r"/// As many as the original sends.*?tube_capsule\";\n","",t,flags=re.S); assert n==1
r("spec 2.4). What nobody takes goes back to a machine that sent it.","spec 2.4). What nobody takes goes back to a machine that sent it. Not drawn\n// here: see planning/horizon-gaps.md.")
r("fn link(game: &Game, at","fn link(game: &mut Game, at")
t,n=re.subn(r"let joined = joins::joins\(mine, &block, opposite\(d\), state\)\s*\.unwrap_or_else\(\|\| slots\(game, next, opposite\(d\)\)\.is_some\(\)\);","let joined = joins::joins(mine, &block, opposite(d), state);\n    let joined = joined.unwrap_or_else(|| {\n        let side = face(opposite(d));\n        game.native_container_slots(next, side).is_some()\n    });",t); assert n==1
a=t.index("type Slots = Vec"); b=t.index("/// `TubeLib.findRoute`"); t=t[:a]+t[b:]
r("None => fits(game, next, side, &item.item),","None => game.native_fits(next, face(side), &bridge::engine_stack(&item.item)),")
t=t.replace("game.world.game_time","game.game_time()")
r("    let put = put == Some(true);\n    if put {\n        game.native_block_entity_sync(at);\n    }\n    put\n","    put == Some(true)\n")
r("    if due {\n        game.native_block_entity_sync(pos);\n    }\n","")
t=t.replace("bridge::string(&load.text())","Tag::String(load.text().as_str().into())")
a=t.index("/// What clients need of a tube"); b=t.index("/// The blocks beside the network at `entry`"); t=t[:a]+t[b:]
tubes=t
p=H+'game.rs';t=open(p).read()
r("    pub fn native_extract_item(","""    /// Whether the container at `pos` takes any of `stack`: put in, then taken back.
    pub fn native_fits(&mut self, pos: [i32; 3], side: Direction, stack: &Stack) -> bool {
        let Some(engine) = self.engine(stack) else {
            return false;
        };
        let Some(items) = self.level.capability(self.host, &ITEMS, pos, Some(side)) else {
            return false;
        };
        let resource = ItemResource::of(&engine);
        let mut fits = false;
        let _ = self.host.transaction(|host, tx| {
            let size = items.size(host);
            fits = (0..size).any(|i| items.insert(host, tx, i, &resource, 1) > 0);
            Err::<(), _>(())
        });
        fits
    }

    pub fn native_extract_item(""")
game=t
p=H+'glue/machines.rs';t=open(p).read()
r("pub fn manager_accept(game: &mut Game, pos: [i32; 3], item: &BufferedItem) -> u32 {","/// Without `real` nothing moves.\npub fn manager_accept(game: &mut Game, pos: [i32; 3], item: &BufferedItem, real: bool) -> u32 {")
r("    insert(game, &source, &item.item, n)\n}","    if !real {\n        return if source.found { n } else { 0 };\n    }\n    insert(game, &source, &item.item, n)\n}")
r("/// The accelerator holds charge; capsules passing it draw on that (see `tubes::send`).","/// The accelerator holds charge, and what passes it for a magtube draws on that.")
i=t.index("pub fn accelerator"); t=t[:i]+t[i:].replace("    put_conductor(","    super::tubes::tick(game, pos, entity, Some(&mut own));\n    put_conductor(",1)
machines=t
p=H+'lib.rs';t=open(p).read()
r('    "redstone_tube",\n    "frame_redstone_tube",\n    "wire_jacketed",\n    "not_gate"','    "pneumatic_tube",\n    "restrictor_tube",\n    "magtube",\n    "frame_tube",\n    "redstone_tube",\n    "frame_redstone_tube",\n    "wire_jacketed",\n    "not_gate"')
r('''
        | "redpower_2:redstone_tube"
        | "redpower_2:frame_redstone_tube" => glue::wires::tick(game, pos),''',''' => glue::wires::tick(game, pos),
        "redpower_2:redstone_tube" | "redpower_2:frame_redstone_tube" => {
            glue::wires::tick(game, pos);
            glue::tubes::tick(game, pos, entity, None);
        }
        "redpower_2:pneumatic_tube"
        | "redpower_2:restrictor_tube"
        | "redpower_2:magtube"
        | "redpower_2:frame_tube" => glue::tubes::tick(game, pos, entity, None),''')
for n,x in (('glue/tubes.rs',tubes),('game.rs',game),('glue/machines.rs',machines),('lib.rs',t)): open(H+n,'w').write(x)
print('written')
