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

