import uPlot from "uplot";

export const MAX_POINTS = 60;

export function createCpuChart(container: HTMLDivElement, width: number): {
    plot: uPlot,
    times: number[],
    data: number[]
} {
    const now = Date.now() / 1000;
    const times: number[] = [];
    const data: number[] = [];

    for (let i = MAX_POINTS; i >= 0; i--) {
        times.push(now - i * 2);
        data.push(0);
    }

    const opts: uPlot.Options = {
        width,
        height: 200,
        legend: {show: false},
        series: [
            {},
            {
                label: "CPU %",
                stroke: "#0d6efd",
                fill: "rgba(13, 110, 253, 0.1)",
                width: 2,
            },
        ],
        axes: [
            {stroke: "#aaa", ticks: {stroke: "#444"}},
            {stroke: "#aaa", ticks: {stroke: "#444"}},
        ],
        scales: {y: {min: 0, max: 100}},
    };

    const plot = new uPlot(opts, [new Float64Array(times), new Float64Array(data)], container);
    return {plot, times, data};
}

export function createNetChart(container: HTMLDivElement, width: number): {
    plot: uPlot,
    times: number[],
    rx: number[],
    tx: number[]
} {
    const now = Date.now() / 1000;
    const times: number[] = [];
    const rx: number[] = [];
    const tx: number[] = [];

    for (let i = MAX_POINTS; i >= 0; i--) {
        times.push(now - i * 2);
        rx.push(0);
        tx.push(0);
    }

    const opts: uPlot.Options = {
        width,
        height: 200,
        legend: {show: false},
        series: [
            {},
            {
                label: "RX",
                stroke: "#198754",
                fill: "rgba(25, 135, 84, 0.1)",
                width: 2,
            },
            {
                label: "TX",
                stroke: "#dc3545",
                fill: "rgba(220, 53, 69, 0.1)",
                width: 2,
            },
        ],
        axes: [
            {stroke: "#aaa", ticks: {stroke: "#444"}},
            {stroke: "#aaa", ticks: {stroke: "#444"}},
        ],
        scales: {y: {min: 0}},
    };

    const plot = new uPlot(opts, [new Float64Array(times), new Float64Array(rx), new Float64Array(tx)], container);
    return {plot, times, rx, tx};
}

export function createMemChart(container: HTMLDivElement, width: number, totalMb: number, color: string): {
    plot: uPlot,
    times: number[],
    data: number[]
} {
    const now = Date.now() / 1000;
    const times: number[] = [];
    const data: number[] = [];

    for (let i = MAX_POINTS; i >= 0; i--) {
        times.push(now - i * 2);
        data.push(0);
    }

    const opts: uPlot.Options = {
        width,
        height: 200,
        legend: {show: false},
        series: [
            {},
            {
                stroke: color,
                fill: color.replace(")", ", 0.1)").replace("rgb", "rgba"),
                width: 2,
            },
        ],
        axes: [
            {stroke: "#aaa", ticks: {stroke: "#444"}},
            {stroke: "#aaa", ticks: {stroke: "#444"}},
        ],
        scales: {y: {min: 0, max: totalMb}},
    };

    const plot = new uPlot(opts, [new Float64Array(times), new Float64Array(data)], container);
    return {plot, times, data};
}

export function createGpuChart(container: HTMLDivElement, width: number): {
    plot: uPlot,
    times: number[],
    data: number[]
} {
    const now = Date.now() / 1000;
    const times: number[] = [];
    const data: number[] = [];

    for (let i = MAX_POINTS; i >= 0; i--) {
        times.push(now - i * 2);
        data.push(0);
    }

    const opts: uPlot.Options = {
        width,
        height: 200,
        legend: {show: false},
        series: [
            {},
            {
                label: "CPU %",
                stroke: "#0d6efd",
                fill: "rgba(13, 110, 253, 0.1)",
                width: 2,
            },
        ],
        axes: [
            {stroke: "#aaa", ticks: {stroke: "#444"}},
            {stroke: "#aaa", ticks: {stroke: "#444"}},
        ],
        scales: {y: {min: 0, max: 100}},
    };

    const plot = new uPlot(opts, [new Float64Array(times), new Float64Array(data)], container);
    return {plot, times, data};
}