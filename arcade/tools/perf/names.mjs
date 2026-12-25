// STRUTHIO: the names of the module's functions, made readable.

/** A piece of a Rust symbol that names nothing a reader needs: a crate's hash, a reference back, a constant. */
const NAMELESS = /^(?:Cs[0-9A-Za-z]*_|s[0-9A-Za-z]*_|B[0-9A-Za-z]*_|K[a-z][0-9a-f]*_)/;

/**
 * A Rust symbol as a path: `_RNvMs_NtNtCsgYVlEFOTMCC_8struthio3gfx5stampNtNtB6_7surface7Surface10stamp_part`
 * to `struthio::gfx::stamp::surface::Surface::stamp_part`. It is a rough
 * reading, enough to recognise a function: it keeps the words of the symbol
 * in their order and drops the grammar between them.
 */
export function readable(symbol) {
  if (!symbol.startsWith('_R')) return symbol;
  const words = [];
  for (let at = 2; at < symbol.length;) {
    const rest = symbol.slice(at);
    const nameless = NAMELESS.exec(rest)?.[0];
    const length = /^\d+/.exec(rest)?.[0];
    if (nameless) {
      at += nameless.length;
    } else if (length) {
      at += length.length + (symbol[at + length.length] === '_' ? 1 : 0);
      words.push(symbol.slice(at, (at += Number(length))));
    } else {
      at++;
    }
  }
  return words.join('::');
}
