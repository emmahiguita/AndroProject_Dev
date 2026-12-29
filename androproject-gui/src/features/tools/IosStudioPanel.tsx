// ============================================================================
// ARCHIVO: IosStudioPanel.tsx
// QUÉ HACE: Panel completo iOS Studio en Herramientas que expone los 3 motores:
//           1) iPhone físico USB (`pymobiledevice3`: status+DDI, apps, install,
//              launch, screenshot, ui, tap HID, crashes .ips, clear, syslog)
//           2) Proyección AirPlay en vivo (`uxplay-windows.exe`, nombre editable)
//           3) Emulador `vphone-windows` (start, stop, health, unlock, clock,
//              apps, top, GPS lat/lon, screenshot, install IPA y put archivo).
// CÓMO FUNCIONA: Consulta `GET /api/ios-studio` y despacha acciones a
//           `POST /api/ios-studio` mostrando la salida real en consola embebida.
// POR QUÉ: Replicar 100% del flujo iOS físico + virtual dentro de ANDRO-IOS (< 200L).
// ============================================================================
'use client';

import React, { useState, useEffect, useCallback } from 'react';
import { Smartphone, Cast, Cpu, RefreshCw, Play, Square, Camera, Trash2, MapPin, Unlock, Package, Terminal, MousePointerClick, Globe } from 'lucide-react';
import { apiUrl } from '@/lib/api-url';
import { useTheme } from '@/hooks/useTheme';
import { Button } from '@/components/ui/Button';

interface IosStudioState {
  pymobiledevice3?: boolean;
  iphone?: { connected?: boolean; name?: string; productType?: string; iosVersion?: string };
  airplay?: { engine?: string; status?: { running?: boolean } };
  vphone?: { available?: boolean; path?: string; version?: string; vmReady?: boolean; smpRecommended?: string };
  devtools?: { cdpRunning?: boolean; cdpUrl?: string; gpsRunning?: boolean };
}

export const IosStudioPanel: React.FC<{ onLog?: (msg: string, type?: 'info' | 'success' | 'error') => void }> = ({ onLog }) => {
  const { dark } = useTheme();
  const [state, setState] = useState<IosStudioState | null>(null);
  const [busy, setBusy] = useState(false);
  const [output, setOutput] = useState('');
  const [ipaPath, setIpaPath] = useState('');
  const [bundleId, setBundleId] = useState('dev.nanoai.nanoai.VRUYRT4G32');
  const [airName, setAirName] = useState('ANDRO-IOS-PC');
  const [tapXY, setTapXY] = useState({ x: '0.5', y: '0.5' });
  const [gps, setGps] = useState({ lat: '6.2442', lon: '-75.5812' });
  const [vphoneMem, setVphoneMem] = useState<'4G' | '6G' | '8G'>('4G');

  const refresh = useCallback(async () => {
    setBusy(true);
    try {
      const res = await fetch(apiUrl('/api/ios-studio'));
      const data = await res.json();
      if (data?.success) setState(data);
    } catch { setOutput('No se pudo consultar /api/ios-studio'); }
    finally { setBusy(false); }
  }, []);

  useEffect(() => { void refresh(); }, [refresh]);

  const runIos = async (engine: 'usb' | 'airplay' | 'vphone', action: string, extra: Record<string, string> = {}) => {
    setBusy(true);
    try {
      const res = await fetch(apiUrl('/api/ios-studio'), {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ engine, action, ...extra }),
      });
      const data = await res.json();
      const text = data.output || data.message || data.error || (data.success ? 'Operación completada' : 'Error');
      setOutput(`[${engine}:${action}] ${text}`);
      onLog?.(`iOS ${engine}:${action} — ${data.success ? 'OK' : text}`, data.success ? 'success' : 'error');
      if (engine === 'airplay') void refresh();
    } catch { setOutput(`[${engine}:${action}] Error de red contra /api/ios-studio`); }
    finally { setBusy(false); }
  };

  const cardCls = dark ? 'bg-zinc-950 border-zinc-800 text-zinc-100' : 'bg-white border-slate-200 text-slate-900 shadow-sm';
  const subCls = dark ? 'bg-zinc-900/70 border-zinc-800' : 'bg-slate-50 border-slate-200';
  const inpCls = `h-7 rounded border px-2 text-xs font-mono bg-transparent ${dark ? 'border-zinc-700' : 'border-slate-300'}`;
  const mutedCls = dark ? 'text-zinc-400' : 'text-slate-600';
  const airRunning = Boolean(state?.airplay?.status?.running);
  const airEngine = state?.airplay?.engine || 'AirPlay';

  return (
    <div className={`rounded-xl border p-2.5 space-y-2 ${cardCls}`}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2.5">
          <div className={`w-8 h-8 rounded-lg border flex items-center justify-center shrink-0 ${subCls}`}><Smartphone size={15} /></div>
          <div>
            <h2 className="text-xs font-bold">iOS Studio Completo (USB CoreDevice · AirPlay UxPlay · vphone-windows)</h2>
            <p className={`text-[11px] ${mutedCls}`}>
              {state?.iphone?.connected
                ? `iPhone USB: ${state.iphone.name} (${state.iphone.productType}, iOS ${state.iphone.iosVersion})`
                : state?.pymobiledevice3 ? 'pymobiledevice3 listo · Conecta iPhone por USB o usa AirPlay / vphone' : 'Comprobando motores iOS...'}
            </p>
          </div>
        </div>
        <Button variant="secondary" size="sm" icon={<RefreshCw size={12} className={busy ? 'animate-spin' : ''} />} onClick={() => { void refresh(); }} disabled={busy}>Actualizar</Button>
      </div>

      {/* 1. iPhone USB (pymobiledevice3) + 2. AirPlay (uxplay-windows) */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
        <div className={`rounded-lg border p-2 space-y-1.5 ${subCls}`}>
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-bold flex items-center gap-1.5"><Smartphone size={13} /> iPhone Físico USB (pymobiledevice3)</span>
            <span className={`text-[10px] font-mono px-1.5 py-0.5 rounded ${state?.iphone?.connected ? 'bg-emerald-500/20 text-emerald-400' : state?.pymobiledevice3 ? 'bg-sky-500/20 text-sky-400' : 'bg-zinc-500/20 text-zinc-400'}`}>
              {state?.iphone?.connected ? 'USB ON' : state?.pymobiledevice3 ? 'Motor listo' : 'Sin USB'}
            </span>
          </div>
          <div className="flex flex-wrap gap-1.5">
            <Button size="sm" variant="secondary" disabled={busy} onClick={() => runIos('usb', 'status')}>Estado+DDI</Button>
            <Button size="sm" variant="secondary" disabled={busy} onClick={() => runIos('usb', 'apps')}>Apps</Button>
            <Button size="sm" variant="secondary" icon={<Camera size={12} />} disabled={busy} onClick={() => runIos('usb', 'screenshot')}>Captura</Button>
            <Button size="sm" variant="secondary" disabled={busy} onClick={() => runIos('usb', 'ui')}>Árbol UI</Button>
            <Button size="sm" variant="secondary" icon={<Terminal size={12} />} disabled={busy} onClick={() => runIos('usb', 'syslog')}>Syslog</Button>
            <Button size="sm" variant="secondary" disabled={busy} onClick={() => runIos('usb', 'crashes')}>Crashes .ips</Button>
            <Button size="sm" variant="secondary" icon={<Trash2 size={12} />} disabled={busy} onClick={() => runIos('usb', 'clear_crashes')}>Limpiar</Button>
            <Button size="sm" variant="secondary" icon={<Play size={12} />} disabled={busy} onClick={() => runIos('usb', 'launch', { bundleId })}>Lanzar</Button>
            <Button size="sm" variant="secondary" icon={<Globe size={12} />} disabled={busy} onClick={() => runIos('usb', 'tabs')}>Tabs Web</Button>
            <Button size="sm" variant={state?.devtools?.cdpRunning ? 'danger' : 'secondary'} icon={<Globe size={12} />} disabled={busy} onClick={() => runIos('usb', state?.devtools?.cdpRunning ? 'cdp_stop' : 'cdp_start')}>
              {state?.devtools?.cdpRunning ? 'Parar CDP :9222' : 'CDP :9222'}
            </Button>
          </div>
          <div className="flex items-center gap-1.5 pt-0.5">
            <input value={tapXY.x} onChange={(e) => setTapXY({ ...tapXY, x: e.target.value })} className={`w-14 ${inpCls}`} placeholder="x" />
            <input value={tapXY.y} onChange={(e) => setTapXY({ ...tapXY, y: e.target.value })} className={`w-14 ${inpCls}`} placeholder="y" />
            <Button size="sm" variant="secondary" icon={<MousePointerClick size={12} />} disabled={busy} onClick={() => runIos('usb', 'tap', tapXY)}>Tap HID</Button>
          </div>
        </div>

        <div className={`rounded-lg border p-2 space-y-1.5 ${subCls}`}>
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-bold flex items-center gap-1.5"><Cast size={13} /> Proyección AirPlay ({airEngine})</span>
            <span className={`text-[10px] font-mono px-1.5 py-0.5 rounded ${airRunning ? 'bg-emerald-500/20 text-emerald-400' : 'bg-zinc-500/20 text-zinc-400'}`}>
              {airRunning ? 'ACTIVO' : 'Detenido'}
            </span>
          </div>
          <div className="flex flex-wrap items-center gap-1.5">
            <input value={airName} onChange={(e) => setAirName(e.target.value)} className={`flex-1 min-w-[120px] ${inpCls}`} placeholder="Nombre AirPlay" />
            <Button size="sm" variant={airRunning ? 'secondary' : 'primary'} icon={<Play size={12} />} disabled={busy || airRunning} onClick={() => runIos('airplay', 'start', { serverName: airName })}>Iniciar 60 FPS</Button>
            <Button size="sm" variant="secondary" icon={<Square size={12} />} disabled={busy || !airRunning} onClick={() => runIos('airplay', 'stop')}>Detener</Button>
            <Button size="sm" variant="secondary" disabled={busy} onClick={() => runIos('airplay', 'fix_network')}>Red 60 FPS</Button>
          </div>
          <p className={`text-[10px] ${mutedCls}`}>En iPhone: Centro de Control → Duplicar pantalla → <strong>{airName || 'ANDRO-IOS [PC]'}</strong></p>
        </div>
      </div>

      {/* 3. Emulador Virtual vphone-windows + Instalador IPA */}
      <div className={`rounded-lg border p-2 space-y-1.5 ${subCls}`}>
        <div className="flex items-center justify-between">
          <span className="text-[11px] font-bold flex items-center gap-1.5"><Cpu size={13} /> Emulador iOS Virtual (vphone-windows)</span>
          <span className={`text-[10px] font-mono px-1.5 py-0.5 rounded ${state?.vphone?.available ? 'bg-emerald-500/20 text-emerald-400' : 'bg-zinc-500/20 text-zinc-400'}`}>
            {state?.vphone?.available ? `v${state.vphone.version || '?'} · ${state.vphone.vmReady ? 'VM OK' : 'Sin Disk.img'}` : 'No hallado'}
          </span>
        </div>
        <div className="flex flex-wrap items-center gap-1.5">
          <select value={vphoneMem} onChange={(e) => setVphoneMem(e.target.value as '4G' | '6G' | '8G')} aria-label="RAM vphone" className={inpCls}>
            <option value="4G">4G Eco</option>
            <option value="6G">6G Bal</option>
            <option value="8G">8G Max</option>
          </select>
          <Button size="sm" variant="secondary" icon={<Play size={12} />} disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'start', { mem: vphoneMem })}>Start</Button>
          <Button size="sm" variant="secondary" icon={<Square size={12} />} disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'stop')}>Stop</Button>
          <Button size="sm" variant="primary" disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'turbo')}>Turbo RAM+CPU</Button>
          <Button size="sm" variant="secondary" icon={<Unlock size={12} />} disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'unlock')}>Unlock</Button>
          <Button size="sm" variant="secondary" disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'health')}>Health</Button>
          <Button size="sm" variant="secondary" disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'memory')}>RAM</Button>
          <Button size="sm" variant="secondary" disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'apps')}>Apps</Button>
          <Button size="sm" variant="secondary" disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'top')}>Top</Button>
          <Button size="sm" variant="secondary" disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'services_trim')}>Trim Svcs</Button>
          <Button size="sm" variant="secondary" icon={<Camera size={12} />} disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'screenshot')}>Captura</Button>
        </div>
        <div className="flex flex-wrap items-center gap-1.5">
          <input value={gps.lat} onChange={(e) => setGps({ ...gps, lat: e.target.value })} className={`w-24 ${inpCls}`} placeholder="Lat" />
          <input value={gps.lon} onChange={(e) => setGps({ ...gps, lon: e.target.value })} className={`w-24 ${inpCls}`} placeholder="Lon" />
          <Button size="sm" variant="secondary" icon={<MapPin size={12} />} disabled={busy} onClick={() => runIos('usb', 'gps_set', gps)}>GPS USB</Button>
          <Button size="sm" variant="secondary" icon={<Trash2 size={12} />} disabled={busy} onClick={() => runIos('usb', 'gps_clear')}>Limpiar GPS</Button>
          <Button size="sm" variant="secondary" icon={<MapPin size={12} />} disabled={busy || !state?.vphone?.available} onClick={() => runIos('vphone', 'location', gps)}>GPS vphone</Button>
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-1.5">
          <input value={ipaPath} onChange={(e) => setIpaPath(e.target.value)} placeholder="Ruta .ipa (ej. C:\...\NanoAI.ipa)" className={`sm:col-span-2 ${inpCls}`} />
          <input value={bundleId} onChange={(e) => setBundleId(e.target.value)} placeholder="Bundle ID" className={inpCls} />
        </div>
        <div className="flex flex-wrap gap-1.5">
          <Button size="sm" variant="secondary" icon={<Package size={12} />} disabled={busy || !ipaPath.trim()} onClick={() => runIos('usb', 'install', { ipaPath })}>Instalar IPA (USB)</Button>
          <Button size="sm" variant="secondary" icon={<Package size={12} />} disabled={busy || !ipaPath.trim() || !state?.vphone?.available} onClick={() => runIos('vphone', 'install', { ipaPath, bundleId })}>Instalar IPA (vphone)</Button>
        </div>
      </div>

      {output && <pre className={`rounded-lg border p-2.5 text-[11px] font-mono whitespace-pre-wrap max-h-44 overflow-y-auto ${subCls}`}>{output}</pre>}
    </div>
  );
};
