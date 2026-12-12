package cleaner

import (
	"io"
	"net/url"
	"strings"

	"golang.org/x/net/html"
)

// ExtractResult مخرجات التنظيف التدفقي لصفحة HTML.
type ExtractResult struct {
	Title       string
	Description string
	CleanText   string
	WordCount   int
	Links       []string
}

var skipTags = map[string]bool{
	"script":   true,
	"style":    true,
	"noscript": true,
	"nav":      true,
	"footer":   true,
	"aside":    true,
	"svg":      true,
	"canvas":   true,
	"iframe":   true,
	"template": true,
	"form":     true,
}

var skipLinkTags = map[string]bool{
	"script":   true,
	"style":    true,
	"noscript": true,
	"svg":      true,
	"canvas":   true,
	"iframe":   true,
	"template": true,
}

var blockTags = map[string]bool{
	"p": true, "div": true, "br": true, "li": true,
	"h1": true, "h2": true, "h3": true, "h4": true, "h5": true, "h6": true,
	"article": true, "section": true, "tr": true, "blockquote": true,
}

var skipExtensions = map[string]bool{
	"pdf": true, "doc": true, "docx": true, "xls": true, "xlsx": true,
	"ppt": true, "pptx": true, "odt": true, "ods": true, "odp": true,
	"rtf": true, "csv": true, "zip": true, "rar": true, "7z": true,
	"tar": true, "gz": true, "bz2": true, "xz": true, "iso": true,
	"dmg": true, "exe": true, "msi": true, "apk": true, "deb": true,
	"rpm": true, "jpg": true, "jpeg": true, "png": true, "gif": true,
	"webp": true, "svg": true, "ico": true, "bmp": true, "tif": true,
	"tiff": true, "avif": true, "mp3": true, "wav": true, "ogg": true,
	"flac": true, "aac": true, "m4a": true, "mp4": true, "mkv": true,
	"avi": true, "mov": true, "wmv": true, "webm": true, "flv": true,
	"css": true, "js": true, "mjs": true, "map": true, "json": true,
	"xml": true, "rss": true, "atom": true, "woff": true, "woff2": true,
	"ttf": true, "otf": true, "eot": true,
}

// CleanHTMLStream يستخرج النص النظيف والروابط بتمريرة واحدة دون بناء شجرة DOM.
func CleanHTMLStream(r io.Reader, baseURL *url.URL) (ExtractResult, error) {
	tokenizer := html.NewTokenizer(r)

	var (
		res           ExtractResult
		textBuf       strings.Builder
		titleBuf      strings.Builder
		skipDepth     int
		skipLinkDepth int
		inTitle       bool
		seenLinks     = make(map[string]struct{})
	)

	for {
		tt := tokenizer.Next()
		switch tt {
		case html.ErrorToken:
			if tokenizer.Err() == io.EOF {
				res.Title = collapseSpaces(titleBuf.String())
				res.CleanText = normalizeTextLines(textBuf.String())
				res.WordCount = len(strings.Fields(res.CleanText))
				return res, nil
			}
			return res, tokenizer.Err()

		case html.StartTagToken, html.SelfClosingTagToken:
			tok := tokenizer.Token()
			tag := strings.ToLower(tok.Data)

			if tag == "meta" {
				var name, content string
				for _, a := range tok.Attr {
					k := strings.ToLower(a.Key)
					if k == "name" || k == "property" {
						name = strings.ToLower(strings.TrimSpace(a.Val))
					} else if k == "content" {
						content = strings.TrimSpace(a.Val)
					}
				}
				if (name == "description" || name == "og:description") && res.Description == "" && content != "" {
					res.Description = collapseSpaces(content)
				}
			}

			if tag == "a" && skipLinkDepth == 0 {
				for _, a := range tok.Attr {
					if strings.EqualFold(a.Key, "href") {
						if resolved, ok := resolveLink(baseURL, a.Val); ok {
							if _, exists := seenLinks[resolved]; !exists {
								seenLinks[resolved] = struct{}{}
								res.Links = append(res.Links, resolved)
							}
						}
						break
					}
				}
			}

			if tt == html.StartTagToken {
				if tag == "title" {
					inTitle = true
				}
				if skipTags[tag] {
					skipDepth++
				}
				if skipLinkTags[tag] {
					skipLinkDepth++
				}
				if skipDepth == 0 && blockTags[tag] {
					textBuf.WriteByte('\n')
				}
			}

		case html.EndTagToken:
			tok := tokenizer.Token()
			tag := strings.ToLower(tok.Data)
			if tag == "title" {
				inTitle = false
			}
			if skipTags[tag] && skipDepth > 0 {
				skipDepth--
			}
			if skipLinkTags[tag] && skipLinkDepth > 0 {
				skipLinkDepth--
			}
			if skipDepth == 0 && blockTags[tag] {
				textBuf.WriteByte('\n')
			}

		case html.TextToken:
			if inTitle {
				titleBuf.WriteString(tokenizer.Token().Data)
				continue
			}
			if skipDepth > 0 {
				continue
			}
			chunk := strings.TrimSpace(tokenizer.Token().Data)
			if chunk != "" {
				textBuf.WriteString(chunk)
				textBuf.WriteByte(' ')
			}
		}
	}
}

func hasNonHTMLExtension(p string) bool {
	segment := p
	if idx := strings.LastIndex(p, "/"); idx >= 0 {
		segment = p[idx+1:]
	}
	dot := strings.LastIndex(segment, ".")
	if dot < 0 || dot == len(segment)-1 {
		return false
	}
	ext := strings.ToLower(segment[dot+1:])
	return skipExtensions[ext]
}

func resolveLink(base *url.URL, rawHref string) (string, bool) {
	href := strings.TrimSpace(rawHref)
	if href == "" || strings.HasPrefix(href, "#") {
		return "", false
	}
	lower := strings.ToLower(href)
	if strings.HasPrefix(lower, "javascript:") || strings.HasPrefix(lower, "mailto:") ||
		strings.HasPrefix(lower, "tel:") || strings.HasPrefix(lower, "data:") {
		return "", false
	}

	ref, err := url.Parse(href)
	if err != nil {
		return "", false
	}
	if base != nil {
		ref = base.ResolveReference(ref)
	}
	if (ref.Scheme != "http" && ref.Scheme != "https") || ref.Host == "" {
		return "", false
	}
	if hasNonHTMLExtension(ref.Path) {
		return "", false
	}

	ref.Fragment = ""
	ref.Scheme = strings.ToLower(ref.Scheme)
	ref.Host = strings.ToLower(ref.Host)
	return ref.String(), true
}

func collapseSpaces(s string) string {
	return strings.Join(strings.Fields(s), " ")
}

func normalizeTextLines(s string) string {
	lines := strings.Split(s, "\n")
	var out []string
	for _, line := range lines {
		cleaned := collapseSpaces(line)
		if cleaned != "" {
			out = append(out, cleaned)
		}
	}
	return strings.Join(out, "\n")
}
