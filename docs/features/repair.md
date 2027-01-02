# Fixing a model (Repair)

Part of [what Encrust can do](../features.md).

**You can:**
- See what the import found: holes, open edges, non-manifold edges, degenerate faces and
  faces wound the wrong way.
- Weld vertices together, with a tolerance you set.
- Flip faces wound the wrong way, and drop faces that enclose nothing.
- Keep the cavity of a model hollowed before it was exported: a shell wound inward inside
  another stays a hollow on import and through every repair, and a hollow model written
  inside out is turned with its cavity.
- Close holes, but only when you ask for it: Repair in the window, `--repair` on the
  command line.
- Open the **Repair** tool: what was found in the picked models (or every model on the
  plate) — holes, open edges, faces without area, faces drawn twice, shells — and, on a
  press, how many pairs of faces cross. Pick the method, set the seam tolerance and the
  smallest speck, and repair, the step and Cancel at the foot of the view — mending,
  finding crossings, joining the shells. The tool row's
  Repair button carries a dot while a model on the plate is broken.
- Keep the supports through a repair, a bridge or a dropped shell: those whose surface is still
  there stay, those that lose it go, and those shaped by hand that the new surface runs into
  or that lose their footing grow again. A note beside the button says so before the press, the
  message after it says how many. Undo brings them back.
- Click a finding to mark it on the models while the Repair tool is open: the rims of the
  holes as lines, faces without area, drawn twice or crossing others as patches. The
  camera flies to the first place and frames it face on from outside the model, round any
  model in the way; each click after goes to the next, and the click after the last puts
  the marks away. The place in view is bright, the rest darker. Marked edges are drawn
  3 points wide at any zoom, wide enough to aim a click at.
- Open a model whose finer patches of surface meet coarser ones and have the seams stitched
  on the way in, without moving or adding a vertex; the model's row says how many. A model
  with a texture keeps its seams until Repair, as does a project saved with them.
- Slice a model whose surface is cracked and lose nothing between the cracks: gaps of up to
  0.05 mm in a layer's outline are joined, and one wider gap is closed by a straight line. An
  outline with several wider gaps, or missing more than a tenth of itself, can still lose
  material: repair the model first.
- Drop specks: open shells under 1 mm² floating apart from the model. A closed shell is
  never dropped, however small.
- Run only part of the repair: close holes, close only the holes a missing face leaves,
  or turn faces.
- Wrap a model made of overlapping parts into one outer surface, or run a deep repair:
  repair, wrap, repair. Shells are joined exactly; a model whose shells do not union
  exactly, such as one crossing itself, keeps the repair alone and says so. A part wholly
  inside another is lost in the wrap; a cavity is kept.
- See how many holes a model has, and how many pairs of faces cross.
- List the shells of one model, pick them by hand or every one under a hundredth of the
  largest, fly to the one picked and drop it, or drop the picked ones together. Hide a
  shell from view by its eye to see what lies behind or inside it, while the list is open.
- Edit by hand in the Repair tool's Faces mode: pick faces with a brush, a whole surface
  with Cmd and Shift, then flip or delete them; or pick two open edges, marked magenta
  over the rest, and bridge them with faces wound as the ones beside them. On the command
  line, `--flip-faces`, `--drop-faces`, `--drop-shells` and `--bridge` do the same by
  number, and `inspect --shells` lists the shells. The model's size and height follow what
  is left of it, after a repair too.

**Guarantees:** a repair never makes a model worse than it was. An open model is never
capped silently.
