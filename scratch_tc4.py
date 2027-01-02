import json, pathlib
R = pathlib.Path('.')
M = R / 'planning/mods'
fe_path = M / 'tconstruct.features.json'
fe = json.loads(fe_path.read_text(encoding='utf-8'))
have = {b['id'] for b in fe['blocks']}
todo = ['alubrass_block','aluminum_block','aluminum_gravel_ore','aluminum_ore','alumite_block','ardite_block','ardite_ore','black_stained_clear_glass','black_stained_clear_glass_pane','blue_stained_clear_glass','blue_stained_clear_glass_pane','bronze_block','brown_stained_clear_glass','brown_stained_clear_glass_pane','cobalt_block','cobalt_gravel_ore','cobalt_ore','congealed_slime','copper_block','copper_gravel_ore','copper_ore','cyan_stained_clear_glass','cyan_stained_clear_glass_pane','ender_block','gold_gravel_ore','gray_stained_clear_glass','gray_stained_clear_glass_pane','green_stained_clear_glass','green_stained_clear_glass_pane','iron_gravel_ore','light_blue_stained_clear_glass','light_blue_stained_clear_glass_pane','light_gray_stained_clear_glass','light_gray_stained_clear_glass_pane','lime_stained_clear_glass','lime_stained_clear_glass_pane','magenta_stained_clear_glass','magenta_stained_clear_glass_pane','manyullyn_block','orange_stained_clear_glass','orange_stained_clear_glass_pane','ore_berries_one','ore_berries_two','part_builder','pattern_chest','pink_stained_clear_glass','pink_stained_clear_glass_pane','purple_stained_clear_glass','purple_stained_clear_glass_pane','red_stained_clear_glass','red_stained_clear_glass_pane','slime_dirt','smeltery_brick','smeltery_controller','steel_block','stencil_table','tin_block','tin_gravel_ore','tin_ore','white_stained_clear_glass','white_stained_clear_glass_pane','yellow_stained_clear_glass','yellow_stained_clear_glass_pane']
new = []
for i in todo:
    if i in have: continue
    c = json.loads((M / 'tconstruct.contract' / f'{i}.json').read_text(encoding='utf-8'))
    e = {'id': i, 'name': c.get('name', i), 'java': c.get('java', ''), 'attributes': c.get('attributes', [])}
    new.append(e)
old = {'metal_block', 'metal_ore', 'ore_gravel', 'glass_block_stained', 'glass_pane_stained'}
fe['blocks'] = [b for b in fe['blocks'] if b['id'] not in old] + new
fe_path.write_text(json.dumps(fe, indent=1, ensure_ascii=False) + '\n', encoding='utf-8')
(M / 'tconstruct.parts' / 'split_blocks.features.json').write_text(json.dumps({'blocks': new}, indent=1, ensure_ascii=False) + '\n', encoding='utf-8')
print('added', len(new), 'removed', len(old))
