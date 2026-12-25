"""The copy table of ui.rs: the k5-sound generators read each fixed string by its row."""
import ast,re
class _Entry:
    def __init__(self, lit, fn): self._g = (None, lit, fn)
    def group(self, k): return self._g[k]
def copy_table(s):
    """(entries, names): the `copy_table!` rows in order; entries mimic the old registry matches."""
    block = s.split('copy_table! {', 1)[1].split('\n}\n', 1)[0]
    rows = re.findall(r'^\s+([a-z0-9_]+)(?: = ("(?:[^"\\]|\\.)*"))?;$', block, re.M)
    entries = [_Entry(lit or None, None if lit else name) for name, lit in rows]
    return entries, {name: ast.literal_eval(lit) for name, lit in rows if lit}
