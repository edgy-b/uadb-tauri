<script>
    export let checked = false;
    export let styles = '';
</script>
  
<input
    type="checkbox"
    bind:checked
    class={`checkbox checkbox-primary ${styles}`}
/>