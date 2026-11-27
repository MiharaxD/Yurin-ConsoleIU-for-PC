import { useEffect, useRef, useState } from "react";
import { useFundo } from "../library/fundo";

type Camada = { chave: number; url: string | null };

/** Tempo para remover a camada de baixo depois que a nova terminou de aparecer (acima de --dur-bg). */
const LIMPEZA_MS = 700;

// Fundo cinemático com crossfade: cada troca empilha uma camada opaca que aparece por cima da anterior.
export function Backdrop() {
  const { url } = useFundo();
  const [camadas, setCamadas] = useState<Camada[]>([{ chave: 0, url: null }]);
  const proxima = useRef(1);

  useEffect(() => {
    const chave = proxima.current++;
    setCamadas((atuais) => [...atuais.slice(-1), { chave, url }]);
    const timer = window.setTimeout(() => setCamadas((atuais) => atuais.filter((c) => c.chave >= chave)), LIMPEZA_MS);
    return () => window.clearTimeout(timer);
  }, [url]);

  return (
    <div className="backdrop" aria-hidden="true">
      {camadas.map((camada) => (
        <div key={camada.chave} className={camada.url ? "backdrop-camada com-arte" : "backdrop-camada"}>
          {camada.url && <img src={camada.url} alt="" />}
        </div>
      ))}
    </div>
  );
}
