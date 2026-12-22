import {createEffect, onCleanup, onMount} from "solid-js";
import {GpuModel} from "../models/GpuModel.ts";
import {createGpuChart, MAX_POINTS} from "../helpers/charts.ts";

export default function GpuChartComponent(props: { gpu: GpuModel }) {
    let chartRef!: HTMLDivElement;
    let chart: ReturnType<typeof createGpuChart> | undefined;

    onMount(() => {
        chart = createGpuChart(chartRef, chartRef.clientWidth);

        const ro = new ResizeObserver(() => {
            chart?.plot.setSize({width: chartRef.clientWidth, height: 200});
        });
        ro.observe(chartRef);

        onCleanup(() => {
            ro.disconnect();
            chart?.plot.destroy();
        });
    });

    createEffect(() => {
        const {utilization} = props.gpu;

        if (!chart) return;

        chart.times.push(Date.now() / 1000);
        chart.data.push(utilization);

        if (chart.times.length > MAX_POINTS) {
            chart.times.shift();
            chart.data.shift();
        }

        chart.plot.setData([new Float64Array(chart.times), new Float64Array(chart.data)]);
    });

    return (
        <div class="card shadow h-100">
            <div class="card-body">
                <h6 class="card-title">
                    <i class="bi bi-gpu-card me-2"></i>
                    {props.gpu.name} — {props.gpu.utilization.toFixed(1)}%
                </h6>
                <div ref={chartRef}></div>
            </div>
        </div>
    );
}