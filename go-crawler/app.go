package main

import (
	"context"
	"runtime"
)

// AppStatus معلومات بيئة التشغيل للتحقق من الجسر بين Go والواجهة الرسومية.
type AppStatus struct {
	Edition    string `json:"edition"`
	GoVersion  string `json:"goVersion"`
	OS         string `json:"os"`
	Arch       string `json:"arch"`
	NumCPU     int    `json:"numCPU"`
	MemLimitMB int    `json:"memLimitMB"`
}

// App الجسر الرئيسي بين الواجهة الرسومية ومحرك الزحف في Go.
type App struct {
	ctx context.Context
}

// NewApp ينشئ نسخة التطبيق.
func NewApp() *App {
	return &App{}
}

func (a *App) startup(ctx context.Context) {
	a.ctx = ctx
}

func (a *App) shutdown(ctx context.Context) {
	// سيتم هنا إغلاق محرك الزحف وقاعدة SQLite WAL بأمان عند اكتمال المرحلة التالية
}

// GetAppStatus تعيد بيانات النظام الحية للواجهة الرسومية.
func (a *App) GetAppStatus() AppStatus {
	return AppStatus{
		Edition:    "Go Edition (Wails v2)",
		GoVersion:  runtime.Version(),
		OS:         runtime.GOOS,
		Arch:       runtime.GOARCH,
		NumCPU:     runtime.NumCPU(),
		MemLimitMB: 256,
	}
}