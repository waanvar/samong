// Only one PUT may be in flight. A later edit must survive an earlier reply,
// even when navigation and the autosave timer both ask to flush it.
export class Draft {
  private pending?: Promise<boolean>;
  private body?: string;
  hash = "";
  revision = 0;

  get dirty() { return this.body !== undefined; }

  edit(body: string) {
    this.body = body;
    this.revision++;
  }

  flush(save: (body: string, hash: string) => Promise<string>, failed: (error: unknown) => void) {
    if (!this.pending) {
      this.pending = this.drain(save, failed).finally(() => { this.pending = undefined; });
    }
    return this.pending;
  }

  private async drain(save: (body: string, hash: string) => Promise<string>, failed: (error: unknown) => void) {
    try {
      while (this.body !== undefined) {
        const revision = this.revision;
        this.hash = await save(this.body, this.hash);
        if (revision === this.revision) this.body = undefined;
      }
      return true;
    } catch (error) {
      failed(error);
      return false;
    }
  }
}
