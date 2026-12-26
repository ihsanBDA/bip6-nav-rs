import { useCallback, useEffect, useState } from 'react';
import { AppShell } from '@astryxdesign/core/AppShell';
import { Badge } from '@astryxdesign/core/Badge';
import { Button } from '@astryxdesign/core/Button';
import { Card } from '@astryxdesign/core/Card';
import { Divider } from '@astryxdesign/core/Divider';
import { Heading } from '@astryxdesign/core/Heading';
import { HStack } from '@astryxdesign/core/HStack';
import { SegmentedControl, SegmentedControlItem } from '@astryxdesign/core/SegmentedControl';
import { Text } from '@astryxdesign/core/Text';
import { TopNav } from '@astryxdesign/core/TopNav';
import { VStack } from '@astryxdesign/core/VStack';

interface HazardBadge {
  kind: 'rail_crossing' | 'fuel_station' | 'speed_camera' | 'sharp_curve';
  label: string;
  distanceMeters: number;
  lat: number;
  lon: number;
}

interface NavPayload {
  active: boolean;
  source: string;
  maneuver: string;
  distanceToTurn: number;
  totalDistance: number;
  etaSeconds: number;
  speedKmh: number;
  speedLimit: number;
  overspeed: boolean;
  offRoute: boolean;
  streetName: string;
  nextStreet: string;
  instruction: string;
  vehicle: 'car' | 'motorcycle' | 'walk' | 'bus';
  arrivalTime: string;
  zoom: number;
  layout: 'solid' | 'overlay';
  theme: 'amoled' | 'light';
  heading: number;
  headingLocked: boolean;
  mapSeq: number;
  routePackSeq: number;
  mapBytes: number;
  renderMs: number;
  haptic: string;
  audioCue: string;
  wakeHint: string;
  hazards: HazardBadge[];
}

interface MbtilesStats {
  path: string;
  tileCount: number;
  minZoom: number | null;
  maxZoom: number | null;
  fileBytes: number;
}

const formatDist = (m: number) =>
  m >= 1000 ? `${(m / 1000).toFixed(1)} km` : `${Math.round(m)} m`;

export function App() {
  const [nav, setNav] = useState<NavPayload | null>(null);
  const [stats, setStats] = useState<MbtilesStats | null>(null);
  const [routePackBytes, setRoutePackBytes] = useState<number>(0);
  const [mapUrl, setMapUrl] = useState('/map.png?v=0');
  const [playing, setPlaying] = useState(false);

  const refresh = useCallback(async () => {
    try {
      const [nRes, sRes, rpRes] = await Promise.all([
        fetch('/api/state'),
        fetch('/api/mbtiles/stats'),
        fetch('/route-pack'),
      ]);
      if (nRes.ok) {
        const data: NavPayload = await nRes.json();
        setNav(data);
        setMapUrl(`/map.png?v=${data.mapSeq}`);
      }
      if (sRes.ok) {
        setStats(await sRes.json());
      }
      if (rpRes.ok) {
        const blob = await rpRes.text();
        setRoutePackBytes(blob.length);
      }
    } catch {
      // Wait for local server.
    }
  }, []);

  useEffect(() => {
    refresh();
    const id = setInterval(refresh, 1500);
    return () => clearInterval(id);
  }, [refresh]);

  const stepSim = useCallback(async () => {
    const res = await fetch('/api/simulate/step', { method: 'POST' });
    if (res.ok) {
      const data: NavPayload = await res.json();
      setNav(data);
      setMapUrl(`/map.png?v=${data.mapSeq}`);
    }
  }, []);

  useEffect(() => {
    if (!playing) return;
    const id = setInterval(stepSim, 1800);
    return () => clearInterval(id);
  }, [playing, stepSim]);

  const updateMode = async (body: Record<string, unknown>) => {
    const res = await fetch('/api/mode', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    });
    if (res.ok) {
      const data: NavPayload = await res.json();
      setNav(data);
      setMapUrl(`/map.png?v=${data.mapSeq}`);
    }
  };

  const sendGmapsMock = async (preset: 'right' | 'left' | 'uturn' | 'arrive') => {
    const samples = {
      right: {
        title: '120 m · Jl. Gatot Subroto',
        text: 'Belok kanan ke Jl. Gatot Subroto • 12 mnt (4,5 km)',
      },
      left: {
        title: '50 m · Jl. Thamrin',
        text: 'Belok kiri ke Jl. Thamrin • 6 mnt (1,8 km)',
      },
      uturn: {
        title: '45 m · Putar Balik Sudirman',
        text: 'Putar balik • 9 mnt (2,6 km)',
      },
      arrive: {
        title: '20 m · Stasiun Sudirman',
        text: 'Anda tiba di tujuan • 1 mnt (20 m)',
      },
    };
    const res = await fetch('/api/gmaps-notify', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ ...samples[preset], app: 'com.google.android.apps.maps' }),
    });
    if (res.ok) {
      const data: NavPayload = await res.json();
      setNav(data);
    }
  };

  return (
    <AppShell
      contentPadding={4}
      topNav={
        <TopNav
          heading={
            <HStack gap={2} align="center">
              <Heading level={3}>bip6-nav-rs</Heading>
              <Badge variant="info" label="Amazfit Bip 6 • 390×450" />
              <Badge variant="success" label="Rust Core + Astryx" />
            </HStack>
          }
          endContent={
            <HStack gap={2} align="center">
              <Badge
                variant={nav?.overspeed ? 'error' : 'neutral'}
                label={nav?.wakeHint ?? 'normal'}
              />
              <Button
                variant={playing ? 'destructive' : 'primary'}
                size="sm"
                label={playing ? 'Stop Simulasi' : 'Auto Simulasi'}
                onClick={() => setPlaying((p) => !p)}
              />
              <Button size="sm" label="Step GPS" onClick={stepSim} />
            </HStack>
          }
        />
      }
    >
      <HStack gap={4} align="start" wrap="wrap">
        <Card padding={4} width={440} elevation="med">
          <VStack gap={3}>
            <HStack justify="between" align="center">
              <Heading level={4}>Live Bip 6 Simulator (390×450)</Heading>
              <Badge
                variant={nav?.source === 'gmaps-bridge' ? 'warning' : 'success'}
                label={nav?.source ?? 'offline'}
              />
            </HStack>

            <Card
              padding={2}
              width={390}
              height={450}
              variant={nav?.theme === 'light' ? 'default' : 'gray'}
            >
              <VStack gap={1} align="stretch">
                <HStack justify="between" align="center">
                  <Heading level={4}>
                    {nav ? formatDist(nav.distanceToTurn) : '--'} • {nav?.maneuver ?? 'idle'}
                  </Heading>
                  <Badge
                    variant={nav?.overspeed ? 'error' : 'warning'}
                    label={nav?.speedLimit ? `MAX ${nav.speedLimit}` : 'NO LIM'}
                  />
                </HStack>
                <Text size="sm">{nav?.instruction ?? 'Menunggu Rust core...'}</Text>
                <Divider />
                <img
                  src={mapUrl}
                  alt="Amazfit Bip 6 rendered 8-bit map"
                  width={374}
                  height={nav?.layout === 'overlay' ? 305 : 268}
                />
                <Divider />
                <HStack justify="between" align="center">
                  <Text size="sm">{nav?.arrivalTime || '-- mnt'}</Text>
                  <Text size="sm">{nav ? formatDist(nav.totalDistance) : '-- km'}</Text>
                  <Text size="sm">{nav ? `${Math.round(nav.speedKmh)} km/j` : '0 km/j'}</Text>
                </HStack>
              </VStack>
            </Card>

            <HStack gap={2} justify="between">
              <Button
                size="sm"
                label="Btn Atas (+ Zoom)"
                onClick={() => updateMode({ zoom: Math.min(18, (nav?.zoom ?? 16) + 1) })}
              />
              <Button
                size="sm"
                label="Btn Bawah (− Zoom)"
                onClick={() => updateMode({ zoom: Math.max(14, (nav?.zoom ?? 16) - 1) })}
              />
              <Button
                size="sm"
                label="Toggle Layout"
                onClick={() =>
                  updateMode({ layout: nav?.layout === 'solid' ? 'overlay' : 'solid' })
                }
              />
            </HStack>
          </VStack>
        </Card>

        <VStack gap={4}>
          <Card padding={4}>
            <VStack gap={3}>
              <Heading level={4}>Kontrol Navigasi & Render</Heading>
              <HStack gap={3} wrap="wrap" align="center">
                <SegmentedControl
                  label="Mode kendaraan"
                  value={nav?.vehicle ?? 'motorcycle'}
                  onChange={(v) => updateMode({ vehicle: v })}
                >
                  <SegmentedControlItem value="motorcycle" label="Motor" />
                  <SegmentedControlItem value="car" label="Mobil" />
                  <SegmentedControlItem value="walk" label="Jalan" />
                  <SegmentedControlItem value="bus" label="Bus" />
                </SegmentedControl>

                <SegmentedControl
                  label="Tema layar"
                  value={nav?.theme ?? 'amoled'}
                  onChange={(v) => updateMode({ theme: v })}
                >
                  <SegmentedControlItem value="amoled" label="AMOLED" />
                  <SegmentedControlItem value="light" label="Light" />
                </SegmentedControl>

                <SegmentedControl
                  label="Layout Bip 6"
                  value={nav?.layout ?? 'solid'}
                  onChange={(v) => updateMode({ layout: v })}
                >
                  <SegmentedControlItem value="solid" label="Solid 390×268" />
                  <SegmentedControlItem value="overlay" label="Overlay 390×450" />
                </SegmentedControl>
              </HStack>

              <Divider />

              <HStack gap={4} wrap="wrap">
                <VStack gap={1}>
                  <Text size="sm">BLE Map PNG</Text>
                  <Heading level={4}>
                    {nav ? `${(nav.mapBytes / 1024).toFixed(1)} KB` : '--'}
                  </Heading>
                </VStack>
                <VStack gap={1}>
                  <Text size="sm">Waktu Render Rust</Text>
                  <Heading level={4}>
                    {nav ? `${nav.renderMs.toFixed(1)} ms` : '--'}
                  </Heading>
                </VStack>
                <VStack gap={1}>
                  <Text size="sm">Failover RoutePack</Text>
                  <Heading level={4}>
                    {routePackBytes ? `${(routePackBytes / 1024).toFixed(2)} KB` : '--'}
                  </Heading>
                </VStack>
                <VStack gap={1}>
                  <Text size="sm">Heading / Lock</Text>
                  <Heading level={4}>
                    {nav
                      ? `${Math.round(nav.heading)}° ${nav.headingLocked ? '(LOCK)' : ''}`
                      : '--'}
                  </Heading>
                </VStack>
              </HStack>
            </VStack>
          </Card>

          <Card padding={4}>
            <VStack gap={3}>
              <Heading level={4}>Test Google Maps / Waze Bridge</Heading>
              <Text size="sm">
                Uji parser notifikasi Bahasa Indonesia di Rust engine dan lihat HUD Bip 6 berubah seketika.
              </Text>
              <HStack gap={2} wrap="wrap">
                <Button size="sm" label="Belok Kanan (120 m)" onClick={() => sendGmapsMock('right')} />
                <Button size="sm" label="Belok Kiri (50 m)" onClick={() => sendGmapsMock('left')} />
                <Button size="sm" label="Putar Balik (45 m)" onClick={() => sendGmapsMock('uturn')} />
                <Button size="sm" label="Tiba di Tujuan" onClick={() => sendGmapsMock('arrive')} />
              </HStack>
            </VStack>
          </Card>

          <Card padding={4}>
            <VStack gap={2}>
              <Heading level={4}>Alert Rail — Hazard Radar, Haptic & Audio</Heading>
              <HStack gap={2} wrap="wrap">
                <Badge variant="info" label={`Haptic: ${nav?.haptic ?? 'none'}`} />
                <Badge variant="cyan" label={`Speaker: ${nav?.audioCue ?? 'none'}`} />
                <Badge
                  variant={nav?.offRoute ? 'error' : 'success'}
                  label={nav?.offRoute ? 'OFF-ROUTE' : 'ON-ROUTE'}
                />
                <Badge
                  variant={nav?.overspeed ? 'error' : 'neutral'}
                  label={nav?.overspeed ? 'OVERSPEED' : 'SPEED OK'}
                />
              </HStack>
              <Divider />
              {nav?.hazards?.length ? (
                nav.hazards.map((h, i) => (
                  <HStack key={`${h.label}-${i}`} justify="between" align="center">
                    <Text size="sm">{h.label}</Text>
                    <Badge variant="warning" label={formatDist(h.distanceMeters)} />
                  </HStack>
                ))
              ) : (
                <Text size="sm">Tidak ada hazard dalam radius 400 m.</Text>
              )}
              <Divider />
              <Text size="sm">
                MBTiles: {stats?.tileCount ?? 0} tile tersimpan ({stats?.path ?? 'none'})
              </Text>
            </VStack>
          </Card>
        </VStack>
      </HStack>
    </AppShell>
  );
}
