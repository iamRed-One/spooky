<script lang="ts" module>
  const paths = {
    general: "M2 4.5h7M12 4.5h2M10.5 3v3M2 8h2M7 8h7M5.5 6.5v3M2 11.5h7M12 11.5h2M10.5 10v3",
    history: "M2.5 8a5.5 5.5 0 1 0 1.7-4L2.5 5.6M2.5 2.5v3.1h3.1M8 5v3.2l2 1.3",
    keyboard: "M1.5 4h13v8h-13zM4 6.5h.01M6.7 6.5h.01M9.3 6.5h.01M12 6.5h.01M5 9.5h6",
    language:
      "M8 1.8a6.2 6.2 0 1 0 0 12.4A6.2 6.2 0 0 0 8 1.8M1.8 8h12.4M8 1.8c3.2 3.6 3.2 8.8 0 12.4M8 1.8c-3.2 3.6-3.2 8.8 0 12.4",
    sound: "M2 6v4h2.5L8 13V3L4.500 6zM10.5 6a3 3 0 0 1 0 4M12.5 4a5.8 5.8 0 0 1 0 8",
    power: "M8 2v5.5M4.7 4a5.5 5.5 0 1 0 6.6 0",
    clock: "M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2M8 4.7V8l2.300 1.400",
    trash: "M2.5 4h11M6 4V2.5h4V4M4 4l.6 9.5h6.8L12 4M6.7 6.8v4M9.3 6.8v4",
    copy: "M5.5 5.5h8v8h-8zM10.5 5.5v-3h-8v8h3",
    check: "M3 8.5l3.3 3.3L13 4.800",
    mic: "M8 1.8a2 2 0 0 0-2 2v4a2 2 0 0 0 4 0v-4a2 2 0 0 0-2-2M3.7 7.500a4.3 4.3 0 0 0 8.6 0M8 11.8v2.4M6 14.2h4",
    lock: "M3.5 7h9v6.5h-9zM5.5 7V5a2.5 2.5 0 0 1 5 0v2M8 9.7v1.2",
    sun: "M8 5.2a2.8 2.8 0 1 0 0 5.6 2.8 2.8 0 0 0 0-5.6M8 1.5v1.300M8 13.2v1.300M1.500 8h1.300M13.2 8h1.300M3.400 3.400l.9.9M11.700 11.700l.9.9M3.400 12.600l.9-.9M11.700 4.300l.9-.9",
    moon: "M13.500 9.800A6 6 0 0 1 6.200 2.500a6 6 0 1 0 7.300 7.300z",
    search: "M7 2.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9M10.3 10.3l3.2 3.2",
  };
</script>

<script lang="ts">
  let { name }: { name: keyof typeof paths } = $props();
</script>

<svg viewBox="0 0 16 16" aria-hidden="true"><path d={paths[name]} /></svg>

<style>
  svg {
    display: block;
    flex: none;
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.1;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
