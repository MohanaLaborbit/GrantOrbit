import { invoke } from "@tauri-apps/api/core";
import sources from "../../funding-core/sources.json";
import countryData from "../../funding-core/countries.json";
import {matchesResearch} from "./research";
export interface FundingSource { id:string; name:string; country:string; homepage:string; endpoint:string|null; method:string; enabled:boolean; review:string; terms:string; notes:string }
export interface Opportunity {id:string;sourceId:string;externalId:string;title:string;funder:string;country:string;url:string;description:string;eligibility:string;language:string;opens:string|null;deadline:string|null;status:string;disciplines:string[];careerStages:string[];fundingType:string;verifiedAt:string;fingerprint:string;detailVerifiedAt:string|null;deadlines?:string[];researchKeywords?:string[]}
export interface Profile {country:string;keywords:string;careerStage:string}
export interface FundingMatch {id:string;score:number;reasons:string[];uncertainties:string[]}
export interface SyncRun {sourceId:string;startedAt:string;finishedAt:string;status:string;count:number;message:string}
export interface FundingAlert {id:string;opportunityId:string;title:string;kind:string;createdAt:string;read:boolean}
export interface Catalogue {copilotSelection?:string[];bundledCatalogueAt?:string|null;sources:FundingSource[];opportunities:Opportunity[];profile:Profile;matches:FundingMatch[];runs:SyncRun[];alerts:FundingAlert[];dailySync:boolean}
export interface CopilotAnswer {question:string;language:string;sourceExcerpts:string;answer:string;model:string;evidence:Opportunity[];generatedAt:string}
export const fundingAttribution="This product uses the Grants.gov API but is not endorsed or certified by the U.S. Department of Health and Human Services.";
export const fundingNative=()=>"__TAURI_INTERNALS__" in window;
export function fundingCatalogue():Promise<Catalogue>{return fundingNative()?invoke("funding_catalogue"):Promise.resolve({sources,opportunities:[],profile:{country:"",keywords:"",careerStage:""},matches:[],runs:[],alerts:[],dailySync:false});}
export async function fundingAction<T>(command:string,args:Record<string,unknown>={}):Promise<T>{if(!fundingNative())throw new Error("Open the desktop app to sync funding, save preferences or use the Copilot. Browser preview contains no sample grants.");return invoke<T>(command,args);}
export interface FundingCountry {code:string;name:string;continent:string}
export const fundingCountries:FundingCountry[]=countryData;
export const countryName=(code:string)=>code==="EU"?"European Union / international programmes":fundingCountries.find(c=>c.code===code)?.name??code;
export const countryContinent=(code:string)=>code==="EU"?"EU":fundingCountries.find(c=>c.code===code)?.continent??"";
export function fundingYears(g:Opportunity):number[]{
  // Fetch/update timestamps and years mentioned in prose never establish a call year.
  return [...new Set([g.opens,g.deadline,...(g.deadlines??[])].filter((d):d is string=>Boolean(d)&&/^\d{4}-\d{2}-\d{2}$/.test(d!)).map(d=>Number(d.slice(0,4))))].sort();
}
export function localFundingDate(now=new Date()):string{return `${now.getFullYear()}-${String(now.getMonth()+1).padStart(2,"0")}-${String(now.getDate()).padStart(2,"0")}`;}
export function deadlineWindow(months:number,today=localFundingDate()):{start:string;end:string}|null {
  if(!Number.isInteger(months)||months<1||months>12)return null;
  const [year,month,day]=today.split("-").map(Number);
  const start=new Date(Date.UTC(year,month-1,day));
  if(!Number.isFinite(start.getTime()))return null;
  if(start.toISOString().slice(0,10)!==today)return null;
  const target=new Date(Date.UTC(year,month-1+months,1));
  const lastDay=new Date(Date.UTC(target.getUTCFullYear(),target.getUTCMonth()+1,0)).getUTCDate();
  target.setUTCDate(Math.min(day,lastDay));
  return {start:today,end:target.toISOString().slice(0,10)};
}
export function matchesDeadlineWindow(g:Opportunity,months:number,today=localFundingDate()):boolean {
  if(months===0)return true;
  const window=deadlineWindow(months,today);
  if(!window)return false;
  return [g.deadline,...(g.deadlines??[])].some(d=>{
    if(!d||!/^\d{4}-\d{2}-\d{2}$/.test(d))return false;
    const parsed=new Date(`${d}T00:00:00Z`);
    return Number.isFinite(parsed.getTime())&&parsed.toISOString().slice(0,10)===d&&d>=window.start&&d<=window.end;
  });
}
const validCallDate=(value:string)=>/^\d{4}-\d{2}-\d{2}$/.test(value)&&Number.isFinite(Date.parse(`${value}T00:00:00Z`))&&new Date(`${value}T00:00:00Z`).toISOString().slice(0,10)===value;
export function isOfficialFundingCall(g:Opportunity):boolean {
  try{
    const url=new URL(g.url);
    if(url.protocol!=="https:"||url.username||url.password)return false;
    const path=decodeURIComponent(url.pathname).replace(/\/$/,"");
    if(g.sourceId==="grants-gov")return ["grants.gov","www.grants.gov"].includes(url.hostname)&&/^\d+$/.test(g.externalId)&&path===`/search-results-detail/${g.externalId}`;
    if(g.sourceId==="eu-sedia")return url.hostname==="ec.europa.eu"&&path.toLowerCase()===`/info/funding-tenders/opportunities/portal/screen/opportunities/topic-details/${g.externalId}`.toLowerCase();
    return false;
  }catch{return false;}
}
export function nextApplicationDeadline(g:Opportunity,today=localFundingDate()):string|null {
  return [...new Set([g.deadline,...(g.deadlines??[])].filter((d):d is string=>Boolean(d)))].filter(d=>validCallDate(d)&&d>=today).sort()[0]??null;
}
export function isOpenFundingCall(g:Opportunity,today=localFundingDate(),includeUndated=false):boolean {
  if(!isOfficialFundingCall(g)||g.status!=="open")return false;
  if(g.opens&&(!validCallDate(g.opens)||g.opens>today))return false;
  const dates=[g.deadline,...(g.deadlines??[])].filter((d):d is string=>Boolean(d));
  if(dates.some(d=>!validCallDate(d)))return false;
  return dates.length?nextApplicationDeadline(g,today)!==null:includeUndated;
}
export function compareOpenFundingCalls(a:Opportunity,b:Opportunity,today=localFundingDate()):number {
  return (nextApplicationDeadline(a,today)??"9999-12-31").localeCompare(nextApplicationDeadline(b,today)??"9999-12-31")||a.title.localeCompare(b.title);
}
export function filterFunding(items:Opportunity[],query:string,country:string,status:string,discipline:string|string[],year:number|null=null,continent="",researchMode:"any"|"all"="any",researchTerms="",deadlineMonths=0,today=localFundingDate()){
  const words=query.toLocaleLowerCase().split(/\s+/).filter(Boolean);
  return items.filter(g=>(!country||g.country===country)&&(!continent||countryContinent(g.country)===continent)&&(!status||g.status===status)&&matchesDeadlineWindow(g,deadlineMonths,today)&&matchesResearch(g,discipline,researchMode,researchTerms)&&(year===null||fundingYears(g).includes(year))&&words.every(w=>`${g.title} ${g.funder} ${g.description} ${g.eligibility} ${g.externalId} ${(g.researchKeywords??[]).join(" ")} ${g.disciplines.join(" ")}`.toLocaleLowerCase().includes(w)));
}
export function countryCoverage(items:Opportunity[],sources:FundingSource[],year:number|null):{country:FundingCountry;records:number;activeSources:number;registeredSources:number}[]{
  const counts=new Map<string,number>();
  for(const g of items){if(year===null||fundingYears(g).includes(year))counts.set(g.country,(counts.get(g.country)??0)+1);}
  return [...fundingCountries,{code:"EU",name:countryName("EU"),continent:"EU"}].map(country=>({country,records:counts.get(country.code)??0,activeSources:sources.filter(s=>s.country===country.code&&s.enabled).length,registeredSources:sources.filter(s=>s.country===country.code).length}));
}

export const continents = [
  {code:"AF",name:"Africa"},{code:"AN",name:"Antarctica"},{code:"AS",name:"Asia"},
  {code:"EU",name:"Europe"},{code:"NA",name:"North America"},
  {code:"OC",name:"Oceania"},{code:"SA",name:"South America"},
];
