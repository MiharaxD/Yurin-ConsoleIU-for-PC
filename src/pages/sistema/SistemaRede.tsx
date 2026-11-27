import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Bluetooth, Lock, Network, RefreshCw, Unplug, Wifi } from "lucide-react";
import { ActionButton } from "../../components/ActionButton";
import { TextField } from "../../components/TextField";
import {
  abrirConfiguracaoWindows,
  buscarRedes,
  conectarWifi,
  desconectarWifi,
  estadoWifi,
  type EstadoWifi,
  type PaginaWindows,
  type RedeWifi,
} from "../../library/api";
import { avisar, textoDoErro } from "../../library/store";
import { focarInicial } from "../../navigation/telas";

/** A busca do Windows leva alguns segundos para trazer redes novas. */
const ESPERA_BUSCA = 4000;

const abrirNoWindows = (pagina: PaginaWindows) => void abrirConfiguracaoWindows(pagina).catch((e) => avisar(textoDoErro(e)));

// Rede: Wi-Fi (lista, conectar com senha, desconectar). Bluetooth e o resto abrem no Configurações do Windows.
export function SistemaRede() {
  const { t } = useTranslation();
  const { ref, focusKey } = useFocusable({ focusKey: "sistema-rede", saveLastFocusedChild: true });
  const [estado, setEstado] = useState<EstadoWifi | null>(null);
  const [buscando, setBuscando] = useState(false);
  const [pedindoSenha, setPedindoSenha] = useState<string | null>(null);
  const [senha, setSenha] = useState("");

  const carregar = () => estadoWifi().then(setEstado, (erro) => avisar(textoDoErro(erro)));

  useEffect(() => {
    void carregar().then(() => focarInicial(() => setFocus("rede-atualizar")));
  }, []);

  useEffect(() => {
    if (pedindoSenha) setFocus("rede-senha");
  }, [pedindoSenha]);

  const atualizar = async () => {
    if (buscando) return;
    setBuscando(true);
    try {
      await buscarRedes();
      await new Promise((r) => setTimeout(r, ESPERA_BUSCA));
      await carregar();
    } catch (erro) {
      avisar(textoDoErro(erro));
    } finally {
      setBuscando(false);
    }
  };

  const conectar = async (ssid: string, comSenha?: string) => {
    avisar(t("sistema.rede.conectando", { ssid }));
    try {
      await conectarWifi(ssid, comSenha);
      setPedindoSenha(null);
      setSenha("");
      // A conexão termina em segundo plano; a lista se atualiza logo depois.
      setTimeout(() => void carregar(), ESPERA_BUSCA);
    } catch (erro) {
      if (erro === "senha-necessaria") setPedindoSenha(ssid);
      avisar(textoDoErro(erro));
    }
  };

  const escolher = (rede: RedeWifi) => {
    if (rede.conectada) return;
    if (!rede.suportada) return abrirNoWindows("wifi");
    if (rede.salva || !rede.protegida) return void conectar(rede.ssid);
    setSenha("");
    setPedindoSenha(rede.ssid);
  };

  const desconectar = async () => {
    try {
      await desconectarWifi();
      setTimeout(() => void carregar(), 1500);
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const conectada = estado?.redes.find((r) => r.conectada);
  const rotulo = (rede: RedeWifi) =>
    [
      rede.ssid,
      `${rede.sinal}%`,
      rede.conectada ? t("sistema.rede.conectada") : rede.salva ? t("sistema.rede.salva") : null,
      rede.suportada ? null : t("sistema.rede.noWindows"),
    ]
      .filter(Boolean)
      .join(" · ");

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <div>
            <h1>{t("sistema.rede.titulo")}</h1>
            <p>{t("sistema.rede.explicacao")}</p>
          </div>
        </header>

        <h2 className="secao-titulo">{t("sistema.rede.wifi")}</h2>
        {estado && !estado.disponivel && <p className="secao-texto">{t("sistema.rede.semWifi")}</p>}
        {estado?.disponivel && (
          <p className="secao-texto">
            {conectada ? t("sistema.rede.conectadoEm", { ssid: conectada.ssid }) : t("sistema.rede.desconectado")}
          </p>
        )}
        <div className="acoes">
          <ActionButton
            focusKey="rede-atualizar"
            estilo="secundaria"
            label={t(buscando ? "sistema.rede.buscando" : "sistema.rede.atualizar")}
            icon={<RefreshCw />}
            disabled={buscando || !estado?.disponivel}
            onSelect={() => void atualizar()}
          />
          {conectada && (
            <ActionButton
              estilo="secundaria"
              label={t("sistema.rede.desconectar")}
              icon={<Unplug />}
              onSelect={() => void desconectar()}
            />
          )}
        </div>

        {pedindoSenha && (
          <>
            <p className="secao-texto">{t("sistema.rede.senhaPara", { ssid: pedindoSenha })}</p>
            <TextField
              tipo="password"
              focusKey="rede-senha"
              label={t("sistema.rede.senha")}
              dica={t("sistema.rede.senhaDica")}
              value={senha}
              onChange={setSenha}
              onEnter={() => void conectar(pedindoSenha, senha)}
            />
            <div className="acoes">
              <ActionButton
                label={t("sistema.rede.conectar")}
                icon={<Wifi />}
                disabled={!senha}
                onSelect={() => void conectar(pedindoSenha, senha)}
              />
              <ActionButton estilo="secundaria" label={t("sistema.cancelar")} onSelect={() => setPedindoSenha(null)} />
            </div>
          </>
        )}

        <div className="acoes">
          {estado?.redes.map((rede) => (
            <ActionButton
              key={rede.ssid}
              estilo="secundaria"
              ativo={rede.conectada}
              label={rotulo(rede)}
              icon={rede.protegida && !rede.salva ? <Lock /> : <Wifi />}
              onSelect={() => escolher(rede)}
            />
          ))}
        </div>

        <h2 className="secao-titulo">{t("sistema.maisOpcoes")}</h2>
        <div className="acoes">
          <ActionButton estilo="secundaria" label={t("sistema.rede.bluetooth")} icon={<Bluetooth />} onSelect={() => abrirNoWindows("bluetooth")} />
          <ActionButton estilo="secundaria" label={t("sistema.rede.outrasOpcoes")} icon={<Network />} onSelect={() => abrirNoWindows("rede")} />
        </div>
      </section>
    </FocusContext.Provider>
  );
}
