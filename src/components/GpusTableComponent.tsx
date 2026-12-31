import {GpusInfo} from "../models/GpuModel.ts";
import {createMemo, For, Show} from "solid-js";
import GpuChart from "./GpuChartComponent.tsx";

export default function GpusTableComponent(props: GpusInfo) {
    const uuids = createMemo(() => props.list?.map((g) => g.uuid) ?? []);

    return (
        <Show when={props.list?.length}
              fallback={
                  <div class="row g-3">
                      <div class="col-md-12 text-center">
                          <div class="alert alert-danger" role="alert">
                              <h3>
                                  Attenzione!
                                  <br/>
                                  <small class="text-body-secondary">Nessuna GPU/NPU rilevata!</small>
                              </h3>
                          </div>
                      </div>
                  </div>
              }>

            <div class="row g-3 mb-3">
                <For each={uuids()}>
                    {(uuid) => {
                        const gpu = createMemo(() => props.list.find((g) => g.uuid === uuid));

                        return (
                            <div classList={{"col-12": true, "col-xl-6": uuids().length > 1}}>
                                <Show when={gpu()}>
                                    {(g) => <GpuChart gpu={g()}/>}
                                </Show>
                            </div>
                        );
                    }}
                </For>
            </div>

            <div class="row g-3">
                <div class="col-12">
                    <div class="table-responsive"
                         style={{height: "80vh", "overflow-y": "auto"}}
                         onMouseEnter={() => props.onPause(true)}
                         onMouseLeave={() => props.onPause(false)}>
                        <table class="table table-striped table-bordered table-hover table-sm align-middle">
                            <thead>
                                <tr>
                                    <th>UUID</th>
                                    <th>Nome</th>
                                    <th>Tipo</th>
                                    <th>No. Core</th>
                                    <th>Utilizzo</th>
                                    <th>Temp</th>
                                    <th>Freq</th>
                                    <th>Consumo</th>
                                    <th>Stato</th>
                                </tr>
                            </thead>
                            <tbody>
                                <For each={props.list}>
                                    {(proc) => (
                                        <tr>
                                            <td>{proc.uuid}</td>
                                            <td>{proc.name}</td>
                                            <td>{proc.device_type}</td>
                                            <td>{proc.gpu_core_count}</td>
                                            <td>{proc.utilization}%</td>
                                            <td>{proc.temperature}</td>
                                            <td>{proc.frequency}</td>
                                            <td>{proc.power_consumption}</td>
                                            <td>{proc.performance_state}</td>
                                        </tr>
                                    )}
                                </For>
                            </tbody>
                        </table>
                    </div>
                </div>
            </div>
        </Show>
    );
}