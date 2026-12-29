// ============================================================================
// ARCHIVO: VphoneQuickControls.tsx
// QUÉ HACE: Panel de control rápido para `vphone-windows` dentro de AndroProject
//           con botones físicos (Home, Wake, Power, Vol+/-), perfil RAM Eco,
//           Turbo RAM+CPU, diagnóstico (`Health`, `RAM`, `Top`, `Apps`) e IPA.
// CÓMO FUNCIONA: Recibe el estado `vphone` y el callback `runIos` desde
//           `IosStudioPanel.tsx`, mostrando estado en vivo (`ACTIVO`/`OFFLINE`).
// POR QUÉ: Hacer que manejar `vphone` desde AndroProject sea inmediato,
//          completo y cómodo en un clic, manteniendo cada archivo < 200 líneas.
// ============================================================================
'use client';

import React, { useState } from 'react';
import { Cpu, Play, Square, Unlock, Camera, MapPin, Trash2, Package, Home, Power, Volume2, Volume1, Sun } from 'lucide-react';
import { Button } from '@/components/ui/Button';

export interface VphoneState {
  available?: boolean;
  version?: string;
  vmReady?: boolean;
  running?: boolean;
}

interface Props {
  vphone?: VphoneState;
  busy: boolean;
  subCls: string;
  inpCls: string;
  ipaPath: string;
  setIpaPath: (v: string) => void;
  bundleId: string;
  setBundleId: (v: string) => void;
  gps: { lat: string; lon: string };
  setGps: (v: { lat: string; lon: string }) => void;
  runIos: (engine: 'usb' | 'airplay' | 'vphone', action: string, extra?: Record<string, string>) => Promise<void>;
}

export const VphoneQuickControls: React.FC<Props> = ({
  vphone, busy, subCls, inpCls, ipaPath, setIpaPath, bundleId, setBundleId, gps, setGps, runIos,
}) => {
  const [mem, setMem] = useState<'4G' | '6G' | '8G'>('4G');
  const ok = Boolean(vphone?.available);
  const running = Boolean(vphone?.running);

  return (
    <div className={`rounded-lg border p-2 space-y-1.5 ${subCls}`}>
      <div className="flex items-center justify-between gap-2">
        <span className="text-[11px] font-bold flex items-center gap-1.5">
          <Cpu size={13} /> Emulador iOS Virtual (vphone-windows)
        </span>
        <div className="flex items-center gap-1.5">
          <span className={`text-[10px] font-mono px-1.5 py-0.5 rounded ${running ? 'bg-emerald-500/20 text-emerald-400' : 'bg-zinc-500/20 text-zinc-400'}`}>
            {running ? 'ACTIVO' : 'OFFLINE'}
          </span>
          <span className={`text-[10px] font-mono px-1.5 py-0.5 rounded ${ok ? 'bg-sky-500/20 text-sky-400' : 'bg-zinc-500/20 text-zinc-400'}`}>
            {ok ? `v${vphone?.version || '?'} · ${vphone?.vmReady ? 'VM OK' : 'Sin Disk.img'}` : 'No hallado'}
          </span>
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-1.5">
        <select value={mem} onChange={(e) => setMem(e.target.value as '4G' | '6G' | '8G')} aria-label="RAM vphone" className={inpCls}>
          <option value="4G">4G Eco</option>
          <option value="6G">6G Bal</option>
          <option value="8G">8G Max</option>
        </select>
        <Button size="sm" variant={running ? 'secondary' : 'primary'} icon={<Play size={12} />} disabled={busy || !ok || running} onClick={() => runIos('vphone', 'start', { mem })}>Start</Button>
        <Button size="sm" variant={running ? 'danger' : 'secondary'} icon={<Square size={12} />} disabled={busy || !ok} onClick={() => runIos('vphone', 'stop')}>Stop</Button>
        <Button size="sm" variant="primary" disabled={busy || !ok} onClick={() => runIos('vphone', 'turbo')}>Turbo RAM+CPU</Button>
        <Button size="sm" variant="secondary" icon={<Unlock size={12} />} disabled={busy || !ok} onClick={() => runIos('vphone', 'unlock')}>Unlock</Button>
        <Button size="sm" variant="secondary" icon={<Home size={12} />} disabled={busy || !ok} onClick={() => runIos('vphone', 'button', { name: 'home' })}>Home</Button>
        <Button size="sm" variant="secondary" icon={<Sun size={12} />} disabled={busy || !ok} onClick={() => runIos('vphone', 'button', { name: 'wake' })}>Wake</Button>
        <Button size="sm" variant="secondary" icon={<Power size={12} />} disabled={busy || !ok} onClick={() => runIos('vphone', 'button', { name: 'power' })}>Power</Button>
        <Button size="sm" variant="secondary" icon={<Volume2 size={12} />} disabled={busy || !ok} onClick={() => runIos('vphone', 'button', { name: 'volume-up' })}>Vol+</Button>
        <Button size="sm" variant="secondary" icon={<Volume1 size={12} />} disabled={busy || !ok} onClick={() => runIos('vphone', 'button', { name: 'volume-down' })}>Vol-</Button>
      </div>

      <div className="flex flex-wrap items-center gap-1.5">
        <Button size="sm" variant="secondary" disabled={busy || !ok} onClick={() => runIos('vphone', 'health')}>Health</Button>
        <Button size="sm" variant="secondary" disabled={busy || !ok} onClick={() => runIos('vphone', 'memory')}>RAM</Button>
        <Button size="sm" variant="secondary" disabled={busy || !ok} onClick={() => runIos('vphone', 'top')}>Top CPU</Button>
        <Button size="sm" variant="secondary" disabled={busy || !ok} onClick={() => runIos('vphone', 'apps')}>Apps</Button>
        <Button size="sm" variant="secondary" disabled={busy || !ok} onClick={() => runIos('vphone', 'services_trim')}>Trim Svcs</Button>
        <Button size="sm" variant="secondary" icon={<Camera size={12} />} disabled={busy || !ok} onClick={() => runIos('vphone', 'screenshot')}>Captura</Button>
      </div>

      <div className="flex flex-wrap items-center gap-1.5">
        <input value={gps.lat} onChange={(e) => setGps({ ...gps, lat: e.target.value })} className={`w-24 ${inpCls}`} placeholder="Lat" />
        <input value={gps.lon} onChange={(e) => setGps({ ...gps, lon: e.target.value })} className={`w-24 ${inpCls}`} placeholder="Lon" />
        <Button size="sm" variant="secondary" icon={<MapPin size={12} />} disabled={busy} onClick={() => runIos('usb', 'gps_set', gps)}>GPS USB</Button>
        <Button size="sm" variant="secondary" icon={<Trash2 size={12} />} disabled={busy} onClick={() => runIos('usb', 'gps_clear')}>Limpiar GPS</Button>
        <Button size="sm" variant="secondary" icon={<MapPin size={12} />} disabled={busy || !ok} onClick={() => runIos('vphone', 'location', gps)}>GPS vphone</Button>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-3 gap-1.5">
        <input value={ipaPath} onChange={(e) => setIpaPath(e.target.value)} placeholder="Ruta .ipa (ej. C:\...\NanoAI.ipa)" className={`sm:col-span-2 ${inpCls}`} />
        <input value={bundleId} onChange={(e) => setBundleId(e.target.value)} placeholder="Bundle ID" className={inpCls} />
      </div>
      <div className="flex flex-wrap gap-1.5">
        <Button size="sm" variant="secondary" icon={<Package size={12} />} disabled={busy || !ipaPath.trim()} onClick={() => runIos('usb', 'install', { ipaPath })}>Instalar IPA (USB)</Button>
        <Button size="sm" variant="secondary" icon={<Package size={12} />} disabled={busy || !ipaPath.trim() || !ok} onClick={() => runIos('vphone', 'install', { ipaPath, bundleId })}>Instalar IPA (vphone)</Button>
      </div>
    </div>
  );
};
