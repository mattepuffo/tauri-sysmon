export interface GpuModel {
    uuid: string,
    time: string,
    name: string,
    device_type: string,
    host_id: string,
    hostname: string,
    instance: string,
    utilization: number,
    ane_utilization: number,
    temperature: number,
    used_memory: number,
    total_memory: number,
    frequency: number,
    power_consumption: number,
    gpu_core_count?: number,
    performance_state?: number,
    fan_speed_rpm?: number,
    detail: Map<string, string>,
}

export interface GpusInfo {
    list: GpuModel[];
    // filter: string;
    // onFilterChange: (filter: string) => void;
    onPause: (paused: boolean) => void;
}