import { marked } from 'marked';

marked.use({ gfm: true, breaks: false });

export function renderMarkdown(content: string): string {
  return marked.parse(content) as string;
}
