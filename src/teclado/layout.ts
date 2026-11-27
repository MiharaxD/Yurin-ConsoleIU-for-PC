// Layout do teclado virtual, inspirado no ABNT2. Os caracteres são símbolos, não texto de interface:
// vão como Unicode para a janela da frente, sem depender do layout configurado no Windows.

export type Tecla =
  | { id: string; tipo: "caractere"; base: string; shift: string; largura?: number }
  | { id: string; tipo: "shift" | "espaco" | "apagar" | "enter" | "esquerda" | "direita"; largura?: number };

export const COLUNAS = 12;

/** Pares "normal + com Shift" de cada linha (letras sobem sozinhas). */
const PARES = [
  ["1!", "2@", "3#", "4$", "5%", "6¨", "7&", "8*", "9(", "0)", "-_", "=+"],
  ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "´`", "[{"],
  ["a", "s", "d", "f", "g", "h", "j", "k", "l", "ç", "~^", "]}"],
  ["\\|", "z", "x", "c", "v", "b", "n", "m", ",<", ".>", ";:", "/?"],
];

const linhaDeCaracteres = (pares: string[], l: number): Tecla[] =>
  pares.map((par, i) => {
    const [base, shift = base.toLocaleUpperCase("pt-BR")] = [...par];
    return { id: `c${l}-${i}`, tipo: "caractere", base, shift };
  });

export const LINHAS: Tecla[][] = [
  ...PARES.map(linhaDeCaracteres),
  [
    { id: "shift", tipo: "shift", largura: 2 },
    { id: "espaco", tipo: "espaco", largura: 4 },
    { id: "esquerda", tipo: "esquerda" },
    { id: "direita", tipo: "direita" },
    { id: "apagar", tipo: "apagar", largura: 2 },
    { id: "enter", tipo: "enter", largura: 2 },
  ],
];

/** Acentos ao segurar a tecla (o primeiro é a própria letra, para desistir sem apagar). */
export const VARIANTES: Record<string, string> = {
  a: "aáàâãä",
  e: "eéèêë",
  i: "iíìîï",
  o: "oóòôõö",
  u: "uúùûü",
  c: "cç",
  n: "nñ",
  ç: "çc",
};

export function caractere(tecla: Extract<Tecla, { tipo: "caractere" }>, maiuscula: boolean) {
  return maiuscula ? tecla.shift : tecla.base;
}

/** Coluna do centro da tecla (para subir e descer sem pular de lado). */
export function colunaDe(linha: Tecla[], indice: number) {
  let inicio = 0;
  for (let i = 0; i < indice; i++) inicio += linha[i].largura ?? 1;
  return inicio + ((linha[indice].largura ?? 1) - 1) / 2;
}

/** Tecla da linha que cobre a coluna. */
export function teclaNaColuna(linha: Tecla[], coluna: number) {
  let inicio = 0;
  for (let i = 0; i < linha.length; i++) {
    const fim = inicio + (linha[i].largura ?? 1);
    if (coluna < fim) return i;
    inicio = fim;
  }
  return linha.length - 1;
}
