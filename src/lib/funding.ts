import { invoke } from "@tauri-apps/api/core";
import sources from "../../funding-core/sources.json";
export interface FundingSource { id:string; name:string; country:string; homepage:string; endpoint:string|null; method:string; enabled:boolean; review:string; terms:string; notes:string }
export interface Opportunity {id:string;sourceId:string;externalId:string;title:string;funder:string;country:string;url:string;description:string;eligibility:string;language:string;opens:string|null;deadline:string|null;status:string;disciplines:string[];careerStages:string[];fundingType:string;verifiedAt:string;fingerprint:string;detailVerifiedAt:string|null}
export interface Profile {country:string;keywords:string;careerStage:string}
export interface FundingMatch {id:string;score:number;reasons:string[];uncertainties:string[]}
export interface SyncRun {sourceId:string;startedAt:string;finishedAt:string;status:string;count:number;message:string}
export interface FundingAlert {id:string;opportunityId:string;title:string;kind:string;createdAt:string;read:boolean}
export interface Catalogue {sources:FundingSource[];opportunities:Opportunity[];profile:Profile;matches:FundingMatch[];runs:SyncRun[];alerts:FundingAlert[];dailySync:boolean}
export interface CopilotAnswer {question:string;language:string;sourceExcerpts:string;answer:string;model:string;evidence:Opportunity[];generatedAt:string}
export const fundingAttribution="This product uses the Grants.gov API but is not endorsed or certified by the U.S. Department of Health and Human Services.";
export const fundingNative=()=>"__TAURI_INTERNALS__" in window;
export function fundingCatalogue():Promise<Catalogue>{return fundingNative()?invoke("funding_catalogue"):Promise.resolve({sources,opportunities:[],profile:{country:"",keywords:"",careerStage:""},matches:[],runs:[],alerts:[],dailySync:false});}
export async function fundingAction<T>(command:string,args:Record<string,unknown>={}):Promise<T>{if(!fundingNative())throw new Error("Open the desktop app to sync funding, save preferences or use the Copilot. Browser preview contains no sample grants.");return invoke<T>(command,args);}
// All filtering is local. Source status is computed by the native catalogue at read time.
export function filterFunding(items:Opportunity[],query:string,country:string,status:string,discipline:string){const words=query.toLocaleLowerCase().split(/\s+/).filter(Boolean);return items.filter(g=>(!country||g.country===country)&&(!status||g.status===status)&&(!discipline||g.disciplines.includes(discipline))&&words.every(w=>`${g.title} ${g.funder} ${g.description} ${g.eligibility} ${g.externalId} ${g.disciplines.join(" ")}`.toLocaleLowerCase().includes(w)));}
