package cleaner

import (
	"net/url"
	"reflect"
	"strings"
	"testing"
)

func TestCleanHTMLStreamArabicAndLinkFiltering(t *testing.T) {
	rawHTML := `<!DOCTYPE html>
	<html lang="ar">
	<head>
		<title>الزاحف القانوني &amp; الذكي</title>
		<meta name="description" content="وصف الصفحة للتجربة">
		<style>body { color: red; }</style>
	</head>
	<body>
		<nav><a href="/statistics">قائمة محذوفة النص</a></nav>
		<article>
			<h1>مرحباً بك في محرك Go</h1>
			<p>محتوى تقني نظيف تماماً بدون شجرة DOM.</p>
			<a href="/article-1#top">مقال أول</a>
			<a href="/files/report.PDF?dl=1">ملف PDF مرفوض</a>
			<a href="/images/banner.jpg">صورة مرفوضة</a>
			<a href="javascript:void(0)">رابط جافاسكربت</a>
			<a href="https://example.org/docs">توثيق خارجي</a>
		</article>
		<template><a href="/tpl-ignored">قالب محذوف</a></template>
		<script>const leaked = "must_not_appear";</script>
		<footer><a href="/about">تذييل محذوف النص</a></footer>
	</body>
	</html>`

	base, err := url.Parse("https://example.com/start/")
	if err != nil {
		t.Fatalf("parse base: %v", err)
	}

	res, err := CleanHTMLStream(strings.NewReader(rawHTML), base)
	if err != nil {
		t.Fatalf("CleanHTMLStream error: %v", err)
	}

	if res.Title != "الزاحف القانوني & الذكي" {
		t.Fatalf("unexpected title: %q", res.Title)
	}
	if res.Description != "وصف الصفحة للتجربة" {
		t.Fatalf("unexpected description: %q", res.Description)
	}
	if !strings.Contains(res.CleanText, "مرحباً بك في محرك Go") {
		t.Fatalf("missing expected Arabic text: %q", res.CleanText)
	}
	for _, forbidden := range []string{"must_not_appear", "قائمة محذوفة النص", "تذييل محذوف النص"} {
		if strings.Contains(res.CleanText, forbidden) {
			t.Fatalf("clean text leaked forbidden fragment %q", forbidden)
		}
	}

	wantLinks := []string{
		"https://example.com/statistics",
		"https://example.com/article-1",
		"https://example.org/docs",
		"https://example.com/about",
	}
	if !reflect.DeepEqual(res.Links, wantLinks) {
		t.Fatalf("links mismatch:\n got: %v\nwant: %v", res.Links, wantLinks)
	}
}
