import {useEffect,useState} from "react";
import {getUserProfile,saveUserProfile,errorMessage} from "../../lib/native";
import type {UserProfile} from "../../lib/types";
import {emptyUserProfile} from "../../lib/userProfile";
export function UserProfilePanel({onSaved}:{onSaved?:(profile:UserProfile)=>void}){
 const [draft,setDraft]=useState<UserProfile>(emptyUserProfile),[loading,setLoading]=useState(true),[busy,setBusy]=useState(false),[notice,setNotice]=useState(""),[error,setError]=useState("");
 useEffect(()=>{let active=true;getUserProfile().then(p=>{if(active)setDraft(p);}).catch(e=>{if(active)setError(errorMessage(e));}).finally(()=>{if(active)setLoading(false);});return ()=>{active=false;};},[]);
 async function save(){setBusy(true);setError("");setNotice("");try{const p=await saveUserProfile(draft);setDraft(p);onSaved?.(p);setNotice("Your profile is saved on this Mac.");}catch(e){setError(errorMessage(e));}finally{setBusy(false);}}
 return <section className="settings-section user-profile-panel" aria-label="Your user profile"><div className="section-heading"><div><h2>Your profile</h2><p>Save your details to personalize this workspace. Profile details are stored locally.</p></div></div><div className="profile-fields">
 <label>Name<input value={draft.name} maxLength={150} autoComplete="name" disabled={loading||busy} onChange={e=>setDraft({...draft,name:e.target.value})} placeholder="Your name"/></label>
 <label>Position<input value={draft.position} maxLength={150} autoComplete="organization-title" disabled={loading||busy} onChange={e=>setDraft({...draft,position:e.target.value})} placeholder="e.g. Research fellow"/></label>
 <label>Organization<input value={draft.organization} maxLength={250} autoComplete="organization" disabled={loading||busy} onChange={e=>setDraft({...draft,organization:e.target.value})} placeholder="University, institute or company"/></label>
 </div><button className="primary-button" disabled={loading||busy} onClick={()=>void save()}>{busy?"Saving…":"Save profile"}</button>{notice&&<p role="status">{notice}</p>}{error&&<p className="workspace-notice" role="alert">{error}</p>}</section>;
}
