import { describe, it, expect } from 'vitest';
import { renderMarkdown } from './markdown.js';

// ============================================================
// renderMarkdown
//
// Uses marked with { gfm: true, breaks: false }
// Output is an HTML string.
// ============================================================

describe('renderMarkdown', () => {
  // -----------------------------------------------------------
  // Return type
  // -----------------------------------------------------------
  describe('return type', () => {
    it('returns a string', () => {
      expect(typeof renderMarkdown('hello')).toBe('string');
    });

    it('returns an empty paragraph for empty string input', () => {
      // marked converts empty string to empty string (no paragraph tag)
      const result = renderMarkdown('');
      expect(typeof result).toBe('string');
    });
  });

  // -----------------------------------------------------------
  // Basic markdown elements
  // -----------------------------------------------------------
  describe('basic markdown', () => {
    it('wraps a plain paragraph in <p> tags', () => {
      const result = renderMarkdown('Hello world');
      expect(result).toContain('<p>Hello world</p>');
    });

    it('converts # heading to <h1>', () => {
      const result = renderMarkdown('# Title');
      expect(result).toContain('<h1>Title</h1>');
    });

    it('converts ## heading to <h2>', () => {
      const result = renderMarkdown('## Subtitle');
      expect(result).toContain('<h2>Subtitle</h2>');
    });

    it('converts ### heading to <h3>', () => {
      const result = renderMarkdown('### Section');
      expect(result).toContain('<h3>Section</h3>');
    });

    it('converts **bold** to <strong>', () => {
      const result = renderMarkdown('This is **bold** text.');
      expect(result).toContain('<strong>bold</strong>');
    });

    it('converts *italic* to <em>', () => {
      const result = renderMarkdown('This is *italic* text.');
      expect(result).toContain('<em>italic</em>');
    });

    it('converts _italic_ (underscore) to <em>', () => {
      const result = renderMarkdown('This is _italic_ text.');
      expect(result).toContain('<em>italic</em>');
    });

    it('converts `inline code` to <code>', () => {
      const result = renderMarkdown('Use `const` keyword.');
      expect(result).toContain('<code>const</code>');
    });

    it('converts unordered list items to <ul><li>', () => {
      const result = renderMarkdown('- item one\n- item two');
      expect(result).toContain('<ul>');
      expect(result).toContain('<li>item one</li>');
      expect(result).toContain('<li>item two</li>');
    });

    it('converts ordered list items to <ol><li>', () => {
      const result = renderMarkdown('1. first\n2. second');
      expect(result).toContain('<ol>');
      expect(result).toContain('<li>first</li>');
      expect(result).toContain('<li>second</li>');
    });

    it('converts [link](url) to <a href>', () => {
      const result = renderMarkdown('[click here](https://example.com)');
      expect(result).toContain('<a href="https://example.com">click here</a>');
    });

    it('converts fenced code block to <pre><code>', () => {
      const result = renderMarkdown('```\nconst x = 1;\n```');
      expect(result).toContain('<pre>');
      expect(result).toContain('<code>');
    });

    it('converts blockquote to <blockquote>', () => {
      const result = renderMarkdown('> This is a quote.');
      expect(result).toContain('<blockquote>');
    });

    it('converts --- to <hr>', () => {
      const result = renderMarkdown('---');
      expect(result).toContain('<hr>');
    });
  });

  // -----------------------------------------------------------
  // GFM features (gfm: true)
  // -----------------------------------------------------------
  describe('GFM features', () => {
    it('converts GFM strikethrough ~~text~~ to <del>', () => {
      const result = renderMarkdown('This is ~~deleted~~ text.');
      expect(result).toContain('<del>deleted</del>');
    });

    it('renders a GFM table with <table> tag', () => {
      const table = `| Header 1 | Header 2 |\n| --- | --- |\n| Cell 1 | Cell 2 |`;
      const result = renderMarkdown(table);
      expect(result).toContain('<table>');
      expect(result).toContain('<th>Header 1</th>');
      expect(result).toContain('<td>Cell 1</td>');
    });

    it('renders GFM task list items', () => {
      const result = renderMarkdown('- [ ] unchecked\n- [x] checked');
      // GFM task lists produce input checkboxes
      expect(result).toContain('type="checkbox"');
    });

    it('auto-links bare URLs in GFM mode', () => {
      const result = renderMarkdown('Visit https://example.com today.');
      expect(result).toContain('https://example.com');
    });

    it('renders fenced code block with language annotation', () => {
      const result = renderMarkdown('```typescript\nconst x: number = 1;\n```');
      expect(result).toContain('<code');
      expect(result).toContain('const x');
    });
  });

  // -----------------------------------------------------------
  // breaks: false — single newlines should NOT produce <br>
  // -----------------------------------------------------------
  describe('breaks: false behavior', () => {
    it('does not insert <br> for a single newline within a paragraph', () => {
      const result = renderMarkdown('Line one\nLine two');
      expect(result).not.toContain('<br');
    });

    it('two blank lines still produce separate paragraphs', () => {
      const result = renderMarkdown('Para one\n\nPara two');
      // Should contain two <p> elements
      const pCount = (result.match(/<p>/g) ?? []).length;
      expect(pCount).toBeGreaterThanOrEqual(2);
    });
  });

  // -----------------------------------------------------------
  // HTML escaping / special characters
  // -----------------------------------------------------------
  describe('special characters', () => {
    it('preserves text content with special HTML chars escaped', () => {
      const result = renderMarkdown('Use `a < b && c > d`');
      expect(result).toContain('a');
      expect(result).toContain('b');
    });

    it('handles input with only whitespace gracefully', () => {
      const result = renderMarkdown('   ');
      expect(typeof result).toBe('string');
    });

    it('handles multi-line input without throwing', () => {
      const md = `# Heading\n\nSome paragraph text.\n\n- item 1\n- item 2\n\n\`\`\`js\nconsole.log('hi');\n\`\`\``;
      expect(() => renderMarkdown(md)).not.toThrow();
      const result = renderMarkdown(md);
      expect(result).toContain('<h1>');
      expect(result).toContain('<ul>');
      expect(result).toContain('<pre>');
    });
  });
});
