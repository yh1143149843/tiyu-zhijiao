<script setup lang="ts">
import * as echarts from "echarts";
import { onBeforeUnmount, onMounted, ref, watch } from "vue";

const props = defineProps<{
  data: { date: string; value: number }[];
  name: string;
  unit?: string | null;
}>();

const el = ref<HTMLDivElement | null>(null);
let chart: echarts.ECharts | null = null;

function render() {
  if (!chart) return;
  chart.setOption({
    title: { text: `${props.name} 进步趋势`, textStyle: { fontSize: 14 } },
    tooltip: { trigger: "axis" },
    grid: { left: 56, right: 24, top: 44, bottom: 32 },
    xAxis: { type: "category", data: props.data.map((d) => d.date) },
    yAxis: { type: "value", name: props.unit ?? undefined },
    series: [
      {
        type: "line",
        data: props.data.map((d) => d.value),
        smooth: true,
        symbolSize: 7,
        areaStyle: { opacity: 0.12 },
        lineStyle: { width: 2, color: "#35705A" },
        itemStyle: { color: "#35705A" },
      },
    ],
  });
}

onMounted(() => {
  chart = echarts.init(el.value as HTMLDivElement);
  render();
});

watch(
  () => props.data,
  () => render(),
  { deep: true }
);

onBeforeUnmount(() => {
  chart?.dispose();
  chart = null;
});
</script>

<template>
  <div ref="el" style="width: 100%; height: 300px"></div>
</template>
