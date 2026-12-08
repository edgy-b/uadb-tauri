<script>
    export let styles = '';
    export let url = '';
</script>

<a class={`btn btn-sm ${styles}`} href={url}>
    <slot />
</a>