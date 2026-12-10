import { useEffect, useRef, useState } from 'react';

import sky from '../../images/sky.webp';

/** Draws the Laravel for Rust animated WebGPU terrain, keeping the sky image as fallback. */
export default function TerrainBackground() {
    const canvas = useRef<HTMLCanvasElement>(null);
    const [rendering, setRendering] = useState(false);

    useEffect(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => {
                if (cancelled || !canvas.current) return;
                return renderTerrain(canvas.current);
            })
            .then((dispose) => {
                if (!dispose) return;
                if (cancelled) return dispose();
                stop = dispose;
                setRendering(true);
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    }, []);

    return (
        <div className="motel-terrain-backdrop" aria-hidden="true">
            {!rendering && <div className="motel-terrain-fallback" style={{ backgroundImage: `url(${sky})` }} />}
            <canvas ref={canvas} className="motel-terrain-canvas" />
        </div>
    );
}
