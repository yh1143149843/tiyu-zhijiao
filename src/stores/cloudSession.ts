import { shallowRef } from "vue";
import { connectCloud } from "../../docs/cloud.js";

export const cloudSession = shallowRef<{ client: ReturnType<typeof connectCloud>; label: string } | null>(null);
