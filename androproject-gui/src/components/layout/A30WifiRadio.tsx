// ============================================================================
// ARCHIVO: A30WifiRadio.tsx
// QUÉ HACE: Interruptor tipo radio ON/OFF en la cabecera para activar o
//           desactivar el Samsung Galaxy A30s (pantalla dañada) por
//           Depuración Wi-Fi ultraestable con reconexión automática.
// CÓMO FUNCIONA: Al activarse arma `tcpip 5555` si el A30s está por USB,
//           enlaza `192.168.0.12:5555`, despierta la pantalla virtual, abre
//           scrcpy y vigila la conexión cada 4s para reconectar sin tocar el móvil.
// POR QUÉ: Dar control instantáneo de 1 clic para un móvil sin pantalla (< 200L).
// ============================================================================
'use client';

import React, { useState, useEffect, useRef, useCallback } from 'react';
import { Wifi } from 'lucide-react';
import { apiUrl } from '@/lib/api-url';
import type { DeviceInfo } from '../../features/types';

const STORAGE_KEY = 'andro_a30_wifi_radio_v1';
const A30_USB_SERIAL = 'R58N21SVSPE';
const A30_DEFAULT_TARGET = '192.168.0.12:5555';
const KEEPALIVE_MS = 8000;

type RadioState = 'off' | 'connecting' | 'online';

interface A30WifiRadioProps {
  devices: DeviceInfo[];
  onSelectSerial: (serial: string) => void;
  onRefresh: () => void;
  onNavigateProjection?: () => void;
}

const postAction = (body: Record<string, unknown>) =>
  fetch(apiUrl('/api/actions'), {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
    .then((r) => r.json())
    .catch(() => ({ success: false }));

function readSaved(): { enabled: boolean; target: string } {
  if (typeof window === 'undefined') return { enabled: false, target: A30_DEFAULT_TARGET };
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return { enabled: false, target: A30_DEFAULT_TARGET };
    const parsed = JSON.parse(raw) as { enabled?: boolean; target?: string };
    return {
      enabled: Boolean(parsed.enabled),
      target: typeof parsed.target === 'string' && parsed.target.includes(':') ? parsed.target : A30_DEFAULT_TARGET,
    };
  } catch {
    return { enabled: false, target: A30_DEFAULT_TARGET };
  }
}

export const A30WifiRadio: React.FC<A30WifiRadioProps> = ({
  devices, onSelectSerial, onRefresh, onNavigateProjection,
}) => {
  const [enabled, setEnabled] = useState(false);
  const [target, setTarget] = useState(A30_DEFAULT_TARGET);
  const [state, setState] = useState<RadioState>('off');
  const [mounted, setMounted] = useState(false);

  const busyRef = useRef(false);
  const devicesRef = useRef(devices);
  const armedUsbRef = useRef(false);

  useEffect(() => {
    devicesRef.current = devices;
    // Si el A30s aparece con otra IP Wi-Fi, la aprende automáticamente.
    const liveWifiA30 = devices.find(
      (d) => d.state === 'device' && d.serial.includes(':') && /a30|sm_a307/i.test(d.model || ''),
    );
    if (liveWifiA30 && liveWifiA30.serial !== target) setTarget(liveWifiA30.serial);
  }, [devices, target]);

  useEffect(() => {
    const saved = readSaved();
    setEnabled(saved.enabled);
    setTarget(saved.target);
    setMounted(true);
  }, []);

  useEffect(() => {
    if (!mounted) return;
    try { localStorage.setItem(STORAGE_KEY, JSON.stringify({ enabled, target })); } catch {}
  }, [enabled, target, mounted]);

  const keepAliveTick = useCallback(async () => {
    if (busyRef.current) return;
    busyRef.current = true;
    try {
      const list = devicesRef.current;
      const usbA30 = list.find((d) => d.state === 'device' && (d.serial === A30_USB_SERIAL || (!d.serial.includes(':') && /a30|sm_a307/i.test(d.model || ''))));
      const wifiA30 = list.find((d) => d.state === 'device' && d.serial === target);

      // Si está por USB y aún no se armó TCP/IP 5555 en esta sesión, lo arma sin tocar la pantalla.
      if (usbA30 && !wifiA30 && !armedUsbRef.current) {
        armedUsbRef.current = true;
        setState('connecting');
        await postAction({ action: 'toggle_wifi_adb', serial: usbA30.serial });
      }

      if (!wifiA30) {
        setState('connecting');
        const res = await postAction({ action: 'connect_adb', target });
        if (res?.success) {
          onRefresh();
          onSelectSerial(target);
          onNavigateProjection?.();
        }
        return;
      }

      // Conexión Wi-Fi activa: despierta el equipo y usa el visor embebido (cero ventanas CMD).
      if (state !== 'online') {
        await postAction({ action: 'keyevent', serial: target, keycode: 'KEYCODE_WAKEUP' });
        onSelectSerial(target);
        onNavigateProjection?.();
      }
      setState('online');
    } finally {
      busyRef.current = false;
    }
  }, [target, state, onRefresh, onSelectSerial, onNavigateProjection]);

  useEffect(() => {
    if (!enabled) {
      setState('off');
      armedUsbRef.current = false;
      return;
    }
    void keepAliveTick();
    const id = setInterval(() => { void keepAliveTick(); }, KEEPALIVE_MS);
    return () => clearInterval(id);
  }, [enabled, keepAliveTick]);

  const handleToggle = async () => {
    if (enabled) {
      setEnabled(false);
      setState('off');
      await postAction({ action: 'stop_screen', serial: target });
      await postAction({ action: 'disconnect_device', serial: target });
      onRefresh();
      return;
    }
    setEnabled(true);
    setState('connecting');
    onSelectSerial(target);
  };

  const dotClass =
    state === 'online'
      ? 'translate-x-3.5 bg-emerald-400'
      : state === 'connecting'
        ? 'translate-x-3.5 bg-amber-400 animate-pulse'
        : 'translate-x-0.5 bg-zinc-400';

  const trackClass =
    state === 'online'
      ? 'bg-emerald-500/25 border-emerald-500/50'
      : state === 'connecting'
        ? 'bg-amber-500/25 border-amber-500/50'
        : 'bg-surface-base border-border-control';

  return (
    <button
      type="button"
      role="switch"
      aria-checked={enabled}
      suppressHydrationWarning
      onClick={() => { void handleToggle(); }}
      title={
        enabled
          ? `A30s Wi-Fi UltraEstable ACTIVO (${target}) · Reconexión automática cada 4s — Click para desactivar`
          : `Activar Samsung A30s por Depuración Wi-Fi UltraEstable (${target})`
      }
      className={`flex h-9 shrink-0 items-center gap-2 rounded-md border px-2.5 text-xs font-semibold transition-colors cursor-pointer ${
        enabled
          ? 'border-emerald-500/50 bg-emerald-500/10 text-text-primary hover:bg-emerald-500/15'
          : 'border-border-control bg-surface-card text-text-secondary hover:bg-surface-overlay'
      }`}
    >
      <Wifi size={14} className={state === 'online' ? 'text-emerald-400' : state === 'connecting' ? 'text-amber-400 animate-pulse' : 'text-text-tertiary'} />
      <span className="whitespace-nowrap">
        {state === 'online' ? 'A30 ON' : state === 'connecting' ? 'A30 buscando…' : 'A30 Wi-Fi'}
      </span>
      <span className={`relative inline-flex h-4 w-7 items-center rounded-full border transition-colors ${trackClass}`}>
        <span className={`inline-block size-3 rounded-full transition-transform ${dotClass}`} />
      </span>
    </button>
  );
};
