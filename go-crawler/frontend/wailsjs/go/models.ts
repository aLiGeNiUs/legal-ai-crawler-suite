export namespace config {
	
	export class AppConfig {
	    language: string;
	    userAgent: string;
	    sameDomainOnly: boolean;
	    includeSubdomains: boolean;
	    strictRobots: boolean;
	    enableSimHash: boolean;
	    redactPii: boolean;
	    maxPages: number;
	    maxDepth: number;
	    concurrency: number;
	    delayMs: number;
	    simhashMaxDist: number;
	    dbPath: string;
	    enableAi: boolean;
	    ollamaEndpoint: string;
	    ollamaModel: string;
	    aiPromptGoal: string;
	    aiMaxInputChar: number;
	    aiTimeoutSec: number;
	
	    static createFrom(source: any = {}) {
	        return new AppConfig(source);
	    }
	
	    constructor(source: any = {}) {
	        if ('string' === typeof source) source = JSON.parse(source);
	        this.language = source["language"];
	        this.userAgent = source["userAgent"];
	        this.sameDomainOnly = source["sameDomainOnly"];
	        this.includeSubdomains = source["includeSubdomains"];
	        this.strictRobots = source["strictRobots"];
	        this.enableSimHash = source["enableSimHash"];
	        this.redactPii = source["redactPii"];
	        this.maxPages = source["maxPages"];
	        this.maxDepth = source["maxDepth"];
	        this.concurrency = source["concurrency"];
	        this.delayMs = source["delayMs"];
	        this.simhashMaxDist = source["simhashMaxDist"];
	        this.dbPath = source["dbPath"];
	        this.enableAi = source["enableAi"];
	        this.ollamaEndpoint = source["ollamaEndpoint"];
	        this.ollamaModel = source["ollamaModel"];
	        this.aiPromptGoal = source["aiPromptGoal"];
	        this.aiMaxInputChar = source["aiMaxInputChar"];
	        this.aiTimeoutSec = source["aiTimeoutSec"];
	    }
	}

}

export namespace engine {
	
	export class CrawlStats {
	    running: boolean;
	    queued: number;
	    visited: number;
	    saved: number;
	    notModified: number;
	    blockedRobots: number;
	    duplicateUrl: number;
	    duplicateContent: number;
	    errors: number;
	    backoffs: number;
	    activeDomains: number;
	    bloomRamKb: number;
	    elapsedSec: number;
	    currentRps: number;
	    lastEvent: string;
	
	    static createFrom(source: any = {}) {
	        return new CrawlStats(source);
	    }
	
	    constructor(source: any = {}) {
	        if ('string' === typeof source) source = JSON.parse(source);
	        this.running = source["running"];
	        this.queued = source["queued"];
	        this.visited = source["visited"];
	        this.saved = source["saved"];
	        this.notModified = source["notModified"];
	        this.blockedRobots = source["blockedRobots"];
	        this.duplicateUrl = source["duplicateUrl"];
	        this.duplicateContent = source["duplicateContent"];
	        this.errors = source["errors"];
	        this.backoffs = source["backoffs"];
	        this.activeDomains = source["activeDomains"];
	        this.bloomRamKb = source["bloomRamKb"];
	        this.elapsedSec = source["elapsedSec"];
	        this.currentRps = source["currentRps"];
	        this.lastEvent = source["lastEvent"];
	    }
	}

}

export namespace main {
	
	export class AppStatus {
	    edition: string;
	    goVersion: string;
	    os: string;
	    arch: string;
	    numCPU: number;
	    memLimitMB: number;
	
	    static createFrom(source: any = {}) {
	        return new AppStatus(source);
	    }
	
	    constructor(source: any = {}) {
	        if ('string' === typeof source) source = JSON.parse(source);
	        this.edition = source["edition"];
	        this.goVersion = source["goVersion"];
	        this.os = source["os"];
	        this.arch = source["arch"];
	        this.numCPU = source["numCPU"];
	        this.memLimitMB = source["memLimitMB"];
	    }
	}

}

export namespace storage {
	
	export class PageRecord {
	    id: number;
	    url: string;
	    host: string;
	    title: string;
	    description: string;
	    cleanText: string;
	    wordCount: number;
	    statusCode: number;
	    etag: string;
	    lastModified: string;
	    simhashHex: string;
	    aiJson: string;
	    depth: number;
	    // Go type: time
	    crawledAt: any;
	
	    static createFrom(source: any = {}) {
	        return new PageRecord(source);
	    }
	
	    constructor(source: any = {}) {
	        if ('string' === typeof source) source = JSON.parse(source);
	        this.id = source["id"];
	        this.url = source["url"];
	        this.host = source["host"];
	        this.title = source["title"];
	        this.description = source["description"];
	        this.cleanText = source["cleanText"];
	        this.wordCount = source["wordCount"];
	        this.statusCode = source["statusCode"];
	        this.etag = source["etag"];
	        this.lastModified = source["lastModified"];
	        this.simhashHex = source["simhashHex"];
	        this.aiJson = source["aiJson"];
	        this.depth = source["depth"];
	        this.crawledAt = this.convertValues(source["crawledAt"], null);
	    }
	
		convertValues(a: any, classs: any, asMap: boolean = false): any {
		    if (!a) {
		        return a;
		    }
		    if (a.slice && a.map) {
		        return (a as any[]).map(elem => this.convertValues(elem, classs));
		    } else if ("object" === typeof a) {
		        if (asMap) {
		            for (const key of Object.keys(a)) {
		                a[key] = new classs(a[key]);
		            }
		            return a;
		        }
		        return new classs(a);
		    }
		    return a;
		}
	}

}

