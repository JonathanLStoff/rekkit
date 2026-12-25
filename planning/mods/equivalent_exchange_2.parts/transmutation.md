# Equivalent Exchange 2 (1.2.5): transmutation, philosopher's stone, tablet

Status: NOT READ. This pass stopped after emc.json and recipes.json; the following were not opened:

- The philosopher's stone click and sneak-click transmutation targets (ItemPhilosopherStone and its transmutation method).
- The in-world block list the stone turns into, and the area by charge level.
- Mob transmutation (which mob changes into which).
- The transmutation tablet's learnable items, knowledge storage, burn slot and search rules (ContainerTransmutation, GuiTransmutation, ItemTransmutationTablet).

Next step: `make java-outline DIR=assets/decompiled/EE2ClientV1.4.6.5 ARGS="--classes"` to find the stone and tablet classes, then `make java-show` per method.
