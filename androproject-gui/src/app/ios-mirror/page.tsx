// ============================================================================
// ARCHIVO: ios-mirror/page.tsx
// QUÉ HACE: Vista dedicada Espejo iOS con pantalla interactiva en vivo por USB
//           (CoreDevice JPEG + toques/arrastres HID 1:1), botones físicos iOS
//           y control del receptor AirPlay (`uxplay-windows.exe`).
// CÓMO FUNCIONA: Detecta automáticamente el iPhone USB vía `/api/device`,
//           monta `ProjectionCanvas` dentro del marco iPhone y despacha
//           botones Home/Atrás/Multitarea/Bloqueo a `POST /api/actions`.
// POR QUÉ: Reemplazar el placeholder "Vídeo integrado no disponible" por
//           control real e inmediato del iPhone desde PC (< 200 líneas).
// ============================================================================
'use client';

import { useState, useEffect, useCallback } from 'react';
import { RefreshCw, Home, ArrowLeft, Layers, Power, Camera, Volume2, Volume1, ClipboardPaste } from 'lucide-react';
import { apiUrl } from '@/lib/api-url';
import { Button } from '@/components/ui/Button';
import { useAirPlayServer } from '@/hooks/useAirPlayServer';
import { ProjectionCanvas, type ZoomState } from '@/components/projection/ProjectionCanvas';
import type { DeviceInfo } from '@/features/types';
import './ios-mirror.css';

export default function IOSMirrorPage() {
  const { status, loading, error, toggleServer, refresh } = useAirPlayServer();
  const [iosDevice, setIosDevice] = useState<DeviceInfo | null>(null);
  const [usbMessage, setUsbMessage] = useState('');
  const [checkingUsb, setCheckingUsb] = useState(false);
  const [zoom, setZoom] = useState<ZoomState>({ scale: 1, ox: 0.5, oy: 0.5 });

  const detectUsb = useCallback(async (silent = false) => {
    if (!silent) setCheckingUsb(true);
    try {
      const res = await fetch(apiUrl('/api/device'), { cache: 'no-store' });
      const data = await res.json();
      const found = Array.isArray(data?.devices)
        ? (data.devices as DeviceInfo[]).find((d) => d.platform === 'ios' || d.serial.startsWith('apple-'))
        : null;
      if (found) {
        setIosDevice({ ...found, resolution: found.resolution || '1179 × 2556', state: 'device' });
        if (!silent) setUsbMessage(`Conectado por USB: ${found.model || found.serial}`);
      } else {
        setIosDevice(null);
        if (!silent) setUsbMessage('Conecta tu iPhone por cable USB y confía en este PC.');
      }
    } catch {
      if (!silent) setUsbMessage('Error consultando /api/device');
    } finally {
      if (!silent) setCheckingUsb(false);
    }
  }, []);

  const fixAirplayNet = async () => {
    setCheckingUsb(true);
    try {
      const res = await fetch(apiUrl('/api/airplay'), {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ action: 'fix_network' }),
      });
      const data = await res.json();
      setUsbMessage(data.message || data.error || 'Configuración de red aplicada');
    } catch { setUsbMessage('No se pudo solicitar ajuste de red Windows'); }
    finally { setCheckingUsb(false); }
  };

  useEffect(() => {
    void detectUsb(true);
    if (!status.running) { void fetch(apiUrl('/api/airplay'), { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ action: 'start' }) }).then(() => refresh()).catch(() => {}); }
    const id = setInterval(() => { void detectUsb(true); }, 6000);
    return () => clearInterval(id);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [detectUsb]);

  const sendAction = async (payload: Record<string, unknown>) => {
    if (!iosDevice?.serial) return;
    await fetch(apiUrl('/api/actions'), {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ serial: iosDevice.serial, ...payload }),
    }).catch(() => {});
  };

  const pasteClipboard = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text) await sendAction({ action: 'input_text', text });
      setUsbMessage(text ? 'Texto pegado al iPhone' : 'Portapapeles vacío');
    } catch { setUsbMessage('Permiso de portapapeles denegado'); }
  };

  const serverReady = status.running;

  return (
    <main className="deviceStage">
      <header className="z-30 flex w-full max-w-4xl shrink-0 flex-wrap items-center gap-2 rounded-lg border border-border bg-surface-card px-3 py-2 shadow-sm">
        <a href="/?nav=projection" className="inline-flex min-h-9 items-center rounded-md border border-border-control px-3 text-xs font-semibold hover:bg-surface-overlay">
          Volver al estudio
        </a>
        <h1 className="text-base font-bold">Espejo iOS</h1>
        <span className={`mr-auto text-xs font-semibold ${iosDevice ? 'text-semantic-success' : serverReady ? 'text-semantic-success' : 'text-text-secondary'}`} role="status">
          {iosDevice ? `USB en vivo · ${iosDevice.model}` : serverReady ? 'AirPlay activo' : 'Esperando iPhone'}
        </span>
        <Button size="sm" variant={serverReady ? 'secondary' : 'primary'} onClick={toggleServer} loading={loading}>
          {serverReady ? 'Detener AirPlay' : 'Iniciar AirPlay 60 FPS'}
        </Button>
        <Button size="sm" variant="secondary" onClick={() => { void fixAirplayNet(); }} loading={checkingUsb}>Red 60 FPS</Button>
        <Button size="sm" variant="secondary" onClick={() => { void detectUsb(false); }} loading={checkingUsb}>USB</Button>
        <Button size="sm" variant="secondary" onClick={() => { refresh(); void detectUsb(true); }} aria-label="Actualizar" title="Actualizar" className="px-2">
          <RefreshCw size={16} />
        </Button>
      </header>

      {(usbMessage || error) && (
        <div role={error ? 'alert' : 'status'} className={`shrink-0 max-w-4xl rounded-md border border-border bg-surface-card px-3 py-1.5 text-xs ${error ? 'text-semantic-danger' : 'text-text-secondary'}`}>
          {error || usbMessage}
        </div>
      )}

      <div className="flex-1 min-h-0 w-full flex items-center justify-center">
        <section className="iphone">
          <div className="screen">
            {iosDevice ? (
              <ProjectionCanvas
                device={iosDevice}
                useMjpegStream={false}
                zoom={zoom}
                setZoom={setZoom}
                className="w-full h-full"
              />
            ) : (
              <div style={{ width: '100%', height: '100%', display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center', gap: '8px', padding: '24px', textAlign: 'center', color: '#a1a1aa' }}>
                <span style={{ fontSize: '13px', fontWeight: 700, color: '#f4f4f5' }}>Conecta tu iPhone por USB o AirPlay</span>
                <span style={{ fontSize: '11px' }}>Al conectar por USB verás la pantalla interactiva aquí mismo. Para 60 FPS en iOS 26 usa AirPlay → ANDRO-IOS [PC].</span>
                <div className="dynamicIsland pointer-events-none"><div className="camera" /></div>
              </div>
            )}
          </div>
        </section>
      </div>

      {iosDevice && (
        <div className="shrink-0 flex flex-wrap items-center justify-center gap-1.5 rounded-lg border border-border bg-surface-card px-2.5 py-1.5 shadow-sm">
          <Button size="sm" variant="secondary" icon={<ArrowLeft size={13} />} onClick={() => { void sendAction({ action: 'keyevent', keycode: 'KEYCODE_BACK' }); }}>Atrás</Button>
          <Button size="sm" variant="secondary" icon={<Home size={13} />} onClick={() => { void sendAction({ action: 'keyevent', keycode: 'KEYCODE_HOME' }); }}>Inicio</Button>
          <Button size="sm" variant="secondary" icon={<Layers size={13} />} onClick={() => { void sendAction({ action: 'keyevent', keycode: 'KEYCODE_APP_SWITCH' }); }}>Apps</Button>
          <Button size="sm" variant="secondary" icon={<Power size={13} />} onClick={() => { void sendAction({ action: 'keyevent', keycode: 'KEYCODE_POWER' }); }}>Bloqueo</Button>
          <Button size="sm" variant="secondary" icon={<Volume1 size={13} />} onClick={() => { void sendAction({ action: 'keyevent', keycode: 'KEYCODE_VOLUME_DOWN' }); }}>Vol -</Button>
          <Button size="sm" variant="secondary" icon={<Volume2 size={13} />} onClick={() => { void sendAction({ action: 'keyevent', keycode: 'KEYCODE_VOLUME_UP' }); }}>Vol +</Button>
          <Button size="sm" variant="secondary" icon={<ClipboardPaste size={13} />} onClick={() => { void pasteClipboard(); }}>Pegar</Button>
          <Button size="sm" variant="secondary" icon={<Camera size={13} />} onClick={() => { void sendAction({ action: 'screenshot' }); setUsbMessage('Captura guardada en Capturas'); }}>Captura</Button>
        </div>
      )}
    </main>
  );
}
