// Caminhos do Windows na interface (o núcleo valida tudo de novo).

const SEPARADOR = "\\";

/** "C:\Jogos" + "Saves" → "C:\Jogos\Saves" (sem barra dobrada na raiz "C:\"). */
export function juntarCaminho(pasta: string, nome: string): string {
  return pasta.endsWith(SEPARADOR) ? `${pasta}${nome}` : `${pasta}${SEPARADOR}${nome}`;
}

/** Pasta de cima: "C:\Jogos\Saves" → "C:\Jogos"; "C:\Jogos" → "C:\"; na raiz, `null`. */
export function pastaAcima(caminho: string): string | null {
  const limpo = caminho.replace(/\\+$/, "");
  const i = limpo.lastIndexOf(SEPARADOR);
  if (i < 0) return null;
  const pai = limpo.slice(0, i);
  return /^[a-z]:$/i.test(pai) ? `${pai}${SEPARADOR}` : pai || null;
}

/** Último trecho do caminho; na raiz, a própria unidade ("C:"). */
export function nomeDoCaminho(caminho: string): string {
  const limpo = caminho.replace(/\\+$/, "");
  return limpo.slice(limpo.lastIndexOf(SEPARADOR) + 1) || limpo;
}

/** Extensão em minúsculas, sem o ponto ("" se não houver). */
export function extensao(nome: string): string {
  const i = nome.lastIndexOf(".");
  return i > 0 ? nome.slice(i + 1).toLowerCase() : "";
}

/** `caminho` é `pasta` ou fica dentro dela (sem diferenciar maiúsculas, como o Windows). */
export function estaDentro(caminho: string, pasta: string): boolean {
  const c = caminho.replace(/\\+$/, "").toLowerCase();
  const p = pasta.replace(/\\+$/, "").toLowerCase();
  return c === p || c.startsWith(`${p}${SEPARADOR}`);
}

/** Mesma regra do núcleo para as extensões de um emulador: "iso, .chd; eboot.bin". Com ponto, casa o nome inteiro. */
export function casaExtensoes(nome: string, extensoes: string): boolean {
  const minusculo = nome.toLowerCase();
  return extensoes
    .split(/[,; ]/)
    .map((e) => e.trim().replace(/^\.+/, "").toLowerCase())
    .filter(Boolean)
    .some((regra) => (regra.includes(".") ? minusculo === regra : minusculo.endsWith(`.${regra}`)));
}
