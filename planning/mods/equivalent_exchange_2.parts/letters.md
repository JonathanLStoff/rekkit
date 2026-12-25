# Letter table: 1.2.5 obfuscated names (as used in the EE2 1.4.6.5 decompile)

Only letters seen in the EE code are listed. `(?)` = inferred from usage, not confirmed against 1.2.5 source.

## Classes
| Letter | Class | Note |
|---|---|---|
| `yr` | Item | |
| `pb` | Block | `pb.n[]` is a per-block-id boolean array (solid/opaque), used in setDefaultDirection (?) |
| `aan` | ItemStack | `new aan(item, count, damage)` |
| `xd` | World | |
| `yw` | EntityPlayer | |
| `nn` | Entity | |
| `acq` | EntityLivingBase | |
| `kw` | TileEntity | |
| `ali` | IBlockAccess | |
| `ady` | NBTTagCompound | |
| `acn` | Material | `acn.e`, `acn.f`, `acn.p` used as block materials (?) |
| `wu` | AxisAlignedBB | |
| `bo` | Vec3 | |
| `pl` | MovingObjectPosition | |
| `io` | IInventory | |
| `vd` | ItemBlock | |
| `ql` | ItemArmor | |
| `agy` | BlockContainer | |
| `dd` | Container | |
| `gb` | GuiContainer | |
| `afu` | KeyBinding | |
| `vl` | RenderBlocks | |
| `um` | Render (RenderManager) | (?) |
| `rt` | EntityFX | (?) |
| `abs` | Packet | (?) |

## Block fields and methods
| Letter | Meaning | Evidence |
|---|---|---|
| `bO` | blockID | `q[this.bO]` light lookup; `a(int,Random,int)` returns it as drop id |
| `bN` | texture index (blockIndexInTexture) | Torch sets `bN = 16`; Pedestal `bN = dmBlockSide` (13) |
| `q` | static int[] light value table, indexed by blockID | `q[this.bO]` |
| `c(float)` | setHardness | Pedestal `c(getHardness(5))` |
| `a(float x6)` | setBlockBounds | Device and Pedestal |
| `a(String)` | setBlockName | `eeStone.a("eeStone")` |
| `a(boolean)` | Torch and Chest/Device call it (?) | purpose unknown |
| `d()` | getRenderType | Pedestal returns the model id |
| `u_()` | createTileEntity | Stone/Device/Chest return TileEntity |
| `c(xd,int,int,int)` | getCollisionBoundingBoxFromPool | Torch returns null |
| `a(int side, int meta)` | getBlockTextureFromSideAndMetadata | Device/Chest/Stone delegate to tile |
| `d(ali,int,int,int,int)` | getBlockTexture(IBlockAccess, x, y, z, side) | Stone |
| `a()` / `b()` | isOpaqueCube / renderAsNormalBlock (?) | Device returns false for both |
| `c(int)` | damageDropped | Stone returns meta |
| `a(int,Random,int)` | idDropped | Stone returns blockID |

## Item fields and methods
| Letter | Meaning | Evidence |
|---|---|---|
| `bR` | maxStackSize | ItemStackable sets 64; Klein star, bag set 1 |
| `bS` | iconIndex (base) | Bag `b(i) = bS + i`; Covalence dust likewise |
| `g(int)` | setMaxDamage | Klein star `g(1001)`; Covalence dust `g(0)` |
| `a(String)` | setItemName | `philStone.a("philStone")` |
| `c(int,int)` | setIconCoord; icon = x (y is 0 everywhere) | EEItem.init |
| `b(int)` | getIconFromDamage | Bag, Covalence dust |
| `a(boolean)` | setHasSubtypes (?) | Bag and Covalence dust call it |
| `ist.d` | stackTagCompound | ItemModEE NBT helpers |
| `ist.i()` | getItemDamage (?) | Bag GUI key `"bag_global" + itemstack.i()` |
| `ist.c` | (?) read as an int passed to getKleinLevel | ItemKleinStar |
| `setNoRepair()` | Forge name, kept | ItemModEE ctor |

## NBT methods (ady)
| Letter | Meaning |
|---|---|
| `c(String)` | hasKey |
| `j(String)` | getString |
| `o(String)` | getBoolean |
| `e(String)` | getShort |
| `f(String)` | getInteger |
| `d(String)` | getByte |
| `g(String)` | getLong |
| `a(String, value)` | setX (type by overload) |

## NOT READ
- Item `ist.a` (stack size), `ist.c` meaning, Item durability and stack for the non-ItemStackable items, Material letters beyond `e`, `f`, `p`, `Entity` and `Player` helpers beyond the ones above.
