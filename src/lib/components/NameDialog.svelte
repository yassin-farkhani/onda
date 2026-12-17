<!--
  Asks for a name (a playlist's, for now). A native modal <dialog>: focus stays
  inside, Escape cancels, Enter confirms. See design/components/Dialog.md.
-->
<script lang="ts">
  let {
    open = $bindable(false),
    title,
    label = "Name",
    value = "",
    confirm,
    onconfirm,
  }: {
    open?: boolean;
    title: string;
    label?: string;
    /** Filled in each time the dialog opens. */
    value?: string;
    confirm: string;
    /** Resolves when done; a rejection shows its message and keeps the dialog open. */
    onconfirm: (name: string) => Promise<void>;
  } = $props();

  let dialog: HTMLDialogElement | undefined = $state();
  let input: HTMLInputElement | undefined = $state();
  let name = $state("");
  let error = $state<string | null>(null);
  let busy = $state(false);
  const id = `name-${Math.random().toString(36).slice(2)}`;

  $effect(() => {
    if (!dialog) return;
    if (open && !dialog.open) {
      name = value;
      error = null;
      dialog.showModal();
      input?.select();
    } else if (!open && dialog.open) {
      dialog.close();
    }
  });

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!name.trim()) {
      error = "Enter a name.";
      return;
    }
    busy = true;
    try {
      await onconfirm(name.trim());
      open = false;
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }
</script>

<dialog bind:this={dialog} class="onda-dialog" aria-labelledby="{id}-title" onclose={() => (open = false)}>
  <form onsubmit={submit}>
    <h2 id="{id}-title" class="onda-dialog__title">{title}</h2>
    <label class="onda-label" for="{id}-input">{label}</label>
    <input
      bind:this={input}
      bind:value={name}
      id="{id}-input"
      class="onda-input"
      type="text"
      autocomplete="off"
      spellcheck="false"
      aria-invalid={error ? "true" : undefined}
      aria-describedby={error ? `${id}-error` : undefined}
    />
    {#if error}<p id="{id}-error" class="error" role="alert">{error}</p>{/if}
    <div class="onda-dialog__actions">
      <button type="button" class="onda-btn" onclick={() => (open = false)}>Cancel</button>
      <button type="submit" class="onda-btn onda-btn--primary" disabled={busy}><span>{confirm}</span></button>
    </div>
  </form>
</dialog>

<style>
  .error {
    margin-top: var(--space-2);
    font: 400 13px/18px var(--font-ui);
    color: var(--danger);
  }
</style>
