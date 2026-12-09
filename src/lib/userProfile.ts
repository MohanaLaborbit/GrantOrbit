import type {UserProfile} from "./types";
export const emptyUserProfile:UserProfile={name:"",position:"",organization:""};
export function profileInitials(name:string):string{return name.trim().split(/\s+/).filter(Boolean).slice(0,2).map(part=>Array.from(part)[0]).join("").toLocaleUpperCase()||"GO";}
export function profileSubtitle(profile:UserProfile):string{return [profile.position,profile.organization].filter(Boolean).join(" · ")||"Local on this Mac";}
