import {Show} from "solid-js";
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

        </div>
    );
}