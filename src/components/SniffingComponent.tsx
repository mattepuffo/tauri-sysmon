import {For, Show} from "solid-js";
import {SniffingProps} from "../models/SniffingProps.ts";

export default function SniffingComponent(props: SniffingProps) {
    return (
        <div>

            <Show when={!props.is_elevated}>
                <div class="row g-3">
                    <div class="col-md-12 text-center">
                        <div class="alert alert-danger" role="alert">
                            <h3>
                                Attenzione!
                                <br/>
                                <small class="text-body-secondary">
                                    Avvia il programma con privilegi elevati!
                                </small>
                            </h3>
                        </div>
                    </div>
                </div>
            </Show>

            <Show when={props.is_elevated}>
                <div class="table-responsive"
                     style={{height: "80vh", "overflow-y": "auto"}}
                     onMouseEnter={() => props.onPause(true)}
                     onMouseLeave={() => props.onPause(false)}>
                    <table class="table table-striped table-bordered table-hover table-sm align-middle">
                        <thead class="sticky-top">
                            <tr>
                                <th scope="col">No.</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For each={props.packets}>
                                {(item) => (
                                    <tr>
                                        <td>{item.no}</td>
                                    </tr>
                                )}
                            </For>
                        </tbody>
                    </table>
                </div>
            </Show>

        </div>
    );
}