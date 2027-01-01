// UI only. A filename is a suggestion, never a project identity or a uniqueness guarantee.
export function backupName(name: string, at = new Date()): string {
  const title = Array.from(name.trim()).slice(0, 44).map((c) =>
    c.codePointAt(0)! < 32 || '<>:"/\\|?*'.includes(c) ? '-' : c,
  ).join('').replace(/^[. ]+|[. ]+$/g, '') || 'Telysta';
  const stamp = at.toISOString().replace(/[-:]/g, '').replace('T', '-').replace('.', '-');
  return `backup-${title}-${stamp}.telysta`;
}
