# @vulyk/client@0.6.0

A TypeScript SDK client for the localhost API.

## Usage

First, install the SDK from npm.

```bash
npm install @vulyk/client --save
```

Next, try it out.


```ts
import {
  Configuration,
  AdminApi,
} from '@vulyk/client';
import type { ApplyRollbackOperationRequest } from '@vulyk/client';

async function example() {
  console.log("🚀 Testing @vulyk/client SDK...");
  const config = new Configuration({ 
    // Configure HTTP bearer authorization: bearer_auth
    accessToken: "YOUR <VULYK_API_TOKEN>",
  });
  const api = new AdminApi(config);

  const body = {
    // ApplyRollbackRequest
    applyRollbackRequest: ...,
  } satisfies ApplyRollbackOperationRequest;

  try {
    const data = await api.applyRollback(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```


## Documentation

### API Endpoints

All URIs are relative to *http://localhost*

| Class | Method | HTTP request | Description
| ----- | ------ | ------------ | -------------
*AdminApi* | [**applyRollback**](docs/AdminApi.md#applyrollbackoperation) | **POST** /api/v1/admin/updates/rollback | Apply rollback
*AdminApi* | [**applyUpdate**](docs/AdminApi.md#applyupdateoperation) | **POST** /api/v1/admin/updates/apply | Apply update
*AdminApi* | [**checkUpdates**](docs/AdminApi.md#checkupdates) | **POST** /api/v1/admin/updates/check | Check updates
*AdminApi* | [**createIntegrationAdminIntegrations**](docs/AdminApi.md#createintegrationadminintegrations) | **POST** /api/v1/admin/integrations | Create integration
*AdminApi* | [**createInvite**](docs/AdminApi.md#createinviteoperation) | **POST** /api/v1/admin/invites | Create invite
*AdminApi* | [**deleteIntegrationAdminIntegrations**](docs/AdminApi.md#deleteintegrationadminintegrations) | **DELETE** /api/v1/admin/integrations/{id} | Delete integration
*AdminApi* | [**deleteSampleData**](docs/AdminApi.md#deletesampledata) | **DELETE** /api/v1/admin/sample-data | Delete sample data
*AdminApi* | [**downloadVersionBackup**](docs/AdminApi.md#downloadversionbackup) | **GET** /api/v1/admin/updates/version-backups/{backup_id}/download | Download version backup
*AdminApi* | [**getJobAdminUpdatesJobs**](docs/AdminApi.md#getjobadminupdatesjobs) | **GET** /api/v1/admin/updates/jobs/{job_id} | Get job
*AdminApi* | [**getPrefs**](docs/AdminApi.md#getprefs) | **GET** /api/v1/admin/updates/preferences | Get prefs
*AdminApi* | [**getSampleData**](docs/AdminApi.md#getsampledata) | **GET** /api/v1/admin/sample-data | Get sample data
*AdminApi* | [**getSettings**](docs/AdminApi.md#getsettings) | **GET** /api/v1/admin/settings | Get settings
*AdminApi* | [**getUpdates**](docs/AdminApi.md#getupdates) | **GET** /api/v1/admin/updates | Get updates
*AdminApi* | [**listAuditEvents**](docs/AdminApi.md#listauditevents) | **GET** /api/v1/admin/audit-events | List audit events
*AdminApi* | [**listIntegrationsAdminIntegrations**](docs/AdminApi.md#listintegrationsadminintegrations) | **GET** /api/v1/admin/integrations | List integrations
*AdminApi* | [**listInvites**](docs/AdminApi.md#listinvites) | **GET** /api/v1/admin/invites | List invites
*AdminApi* | [**listJobs**](docs/AdminApi.md#listjobs) | **GET** /api/v1/admin/updates/jobs | List jobs
*AdminApi* | [**listProviders**](docs/AdminApi.md#listproviders) | **GET** /api/v1/admin/sso/providers | List providers
*AdminApi* | [**listVersionBackups**](docs/AdminApi.md#listversionbackups) | **GET** /api/v1/admin/updates/version-backups | List version backups
*AdminApi* | [**patchProvider**](docs/AdminApi.md#patchprovider) | **PATCH** /api/v1/admin/sso/providers/{id} | PATCH is retained as a compatibility alias and is documented separately so the OpenAPI contract exactly matches the Axum method table.
*AdminApi* | [**putPrefs**](docs/AdminApi.md#putprefs) | **PUT** /api/v1/admin/updates/preferences | Put prefs
*AdminApi* | [**putSettings**](docs/AdminApi.md#putsettings) | **PUT** /api/v1/admin/settings | Put settings
*AdminApi* | [**reseedSampleData**](docs/AdminApi.md#reseedsampledataoperation) | **POST** /api/v1/admin/sample-data/reseed | Reseed sample data
*AdminApi* | [**revokeInvite**](docs/AdminApi.md#revokeinvite) | **DELETE** /api/v1/admin/invites/{id} | Revoke invite
*AdminApi* | [**updateProvider**](docs/AdminApi.md#updateprovider) | **PUT** /api/v1/admin/sso/providers/{id} | Update provider
*AttachmentsApi* | [**createAttachment**](docs/AttachmentsApi.md#createattachment) | **POST** /api/v1/projects/{project_id}/attachments | Create attachment
*AttachmentsApi* | [**deleteAttachment**](docs/AttachmentsApi.md#deleteattachment) | **DELETE** /api/v1/projects/{project_id}/attachments/{attachment_id} | Delete attachment
*AttachmentsApi* | [**downloadAttachment**](docs/AttachmentsApi.md#downloadattachment) | **GET** /api/v1/projects/{project_id}/attachments/{attachment_id} | Download attachment
*AttachmentsApi* | [**listAttachments**](docs/AttachmentsApi.md#listattachments) | **GET** /api/v1/projects/{project_id}/attachments | List attachments
*AuthApi* | [**authStatus**](docs/AuthApi.md#authstatus) | **GET** /api/v1/auth/status | Auth status
*AuthApi* | [**bootstrap**](docs/AuthApi.md#bootstrapoperation) | **POST** /api/v1/auth/bootstrap | Bootstrap
*AuthApi* | [**changePassword**](docs/AuthApi.md#changepasswordoperation) | **POST** /api/v1/auth/change-password | Change password
*AuthApi* | [**getRoleMatrix**](docs/AuthApi.md#getrolematrix) | **GET** /api/v1/roles/matrix | Get role matrix
*AuthApi* | [**login**](docs/AuthApi.md#loginoperation) | **POST** /api/v1/auth/login | Login
*AuthApi* | [**logout**](docs/AuthApi.md#logout) | **POST** /api/v1/auth/logout | Logout
*AuthApi* | [**me**](docs/AuthApi.md#me) | **GET** /api/v1/auth/me | Me
*AuthApi* | [**register**](docs/AuthApi.md#registeroperation) | **POST** /api/v1/auth/register | Register
*AuthApi* | [**setupComplete**](docs/AuthApi.md#setupcomplete) | **POST** /api/v1/setup/complete | Setup complete
*AuthApi* | [**setupStatus**](docs/AuthApi.md#setupstatus) | **GET** /api/v1/setup/status | Setup status
*AuthApi* | [**ssoCallback**](docs/AuthApi.md#ssocallback) | **GET** /api/v1/auth/sso/callback | Sso callback
*AuthApi* | [**ssoProviders**](docs/AuthApi.md#ssoproviders) | **GET** /api/v1/auth/sso/providers | Sso providers
*AuthApi* | [**ssoStart**](docs/AuthApi.md#ssostart) | **GET** /api/v1/auth/sso/{key}/start | Sso start
*AuthApi* | [**updateMe**](docs/AuthApi.md#updatemeoperation) | **PATCH** /api/v1/auth/me | Update me
*AutomationRepoApi* | [**createRepo**](docs/AutomationRepoApi.md#createrepo) | **POST** /api/v1/automation-repos | Create repo
*AutomationRepoApi* | [**deleteRepo**](docs/AutomationRepoApi.md#deleterepo) | **DELETE** /api/v1/projects/{project_id}/automation-repo | Delete repo
*AutomationRepoApi* | [**deleteRepoById**](docs/AutomationRepoApi.md#deleterepobyid) | **DELETE** /api/v1/automation-repos/{id} | Delete repo by id
*AutomationRepoApi* | [**getRepo**](docs/AutomationRepoApi.md#getrepo) | **GET** /api/v1/projects/{project_id}/automation-repo | Get repo
*AutomationRepoApi* | [**getRepoById**](docs/AutomationRepoApi.md#getrepobyid) | **GET** /api/v1/automation-repos/{id} | Get repo by id
*AutomationRepoApi* | [**listBranchesPreview**](docs/AutomationRepoApi.md#listbranchespreview) | **POST** /api/v1/automation-repos/branches | List branches preview
*AutomationRepoApi* | [**listProjectRepos**](docs/AutomationRepoApi.md#listprojectrepos) | **GET** /api/v1/projects/{project_id}/automation-repos | List project repos
*AutomationRepoApi* | [**listRepoBranches**](docs/AutomationRepoApi.md#listrepobranches) | **GET** /api/v1/automation-repos/{id}/branches | List repo branches
*AutomationRepoApi* | [**listRepoPulls**](docs/AutomationRepoApi.md#listrepopulls) | **GET** /api/v1/automation-repos/{id}/pulls | List repo pulls
*AutomationRepoApi* | [**listRepos**](docs/AutomationRepoApi.md#listrepos) | **GET** /api/v1/automation-repos | List repos
*AutomationRepoApi* | [**reindexRepo**](docs/AutomationRepoApi.md#reindexrepo) | **POST** /api/v1/projects/{project_id}/automation-repo/reindex | Reindex repo
*AutomationRepoApi* | [**reindexRepoById**](docs/AutomationRepoApi.md#reindexrepobyid) | **POST** /api/v1/automation-repos/{id}/reindex | Reindex repo by id
*AutomationRepoApi* | [**setProjectDefaultRepo**](docs/AutomationRepoApi.md#setprojectdefaultrepo) | **PUT** /api/v1/projects/{project_id}/automation-repos/default | Set project default repo
*AutomationRepoApi* | [**setRepoProjects**](docs/AutomationRepoApi.md#setrepoprojects) | **PUT** /api/v1/automation-repos/{id}/projects | Set repo projects
*AutomationRepoApi* | [**testRepo**](docs/AutomationRepoApi.md#testrepo) | **POST** /api/v1/projects/{project_id}/automation-repo/test | Test repo
*AutomationRepoApi* | [**testRepoById**](docs/AutomationRepoApi.md#testrepobyid) | **POST** /api/v1/automation-repos/{id}/test | Test repo by id
*AutomationRepoApi* | [**testRepoPreview**](docs/AutomationRepoApi.md#testrepopreview) | **POST** /api/v1/automation-repos/test | Test repo preview
*AutomationRepoApi* | [**updateRepo**](docs/AutomationRepoApi.md#updaterepo) | **PATCH** /api/v1/automation-repos/{id} | Update repo
*AutomationRepoApi* | [**upsertRepo**](docs/AutomationRepoApi.md#upsertrepo) | **PUT** /api/v1/projects/{project_id}/automation-repo | Upsert repo
*BackupsApi* | [**createDestination**](docs/BackupsApi.md#createdestination) | **POST** /api/v1/admin/backups/destinations | Create destination
*BackupsApi* | [**createPolicy**](docs/BackupsApi.md#createpolicy) | **POST** /api/v1/admin/backups/policies | Create policy
*BackupsApi* | [**deleteDestination**](docs/BackupsApi.md#deletedestination) | **DELETE** /api/v1/admin/backups/destinations/{id} | Delete destination
*BackupsApi* | [**deletePolicy**](docs/BackupsApi.md#deletepolicy) | **DELETE** /api/v1/admin/backups/policies/{id} | Delete policy
*BackupsApi* | [**downloadRun**](docs/BackupsApi.md#downloadrun) | **GET** /api/v1/admin/backups/runs/{id}/download | Download run
*BackupsApi* | [**getDestination**](docs/BackupsApi.md#getdestination) | **GET** /api/v1/admin/backups/destinations/{id} | Get destination
*BackupsApi* | [**getRunAdminBackupsRuns**](docs/BackupsApi.md#getrunadminbackupsruns) | **GET** /api/v1/admin/backups/runs/{id} | Get run
*BackupsApi* | [**listDestinations**](docs/BackupsApi.md#listdestinations) | **GET** /api/v1/admin/backups/destinations | List destinations
*BackupsApi* | [**listPolicies**](docs/BackupsApi.md#listpolicies) | **GET** /api/v1/admin/backups/policies | List policies
*BackupsApi* | [**listRunsAdminBackupsRuns**](docs/BackupsApi.md#listrunsadminbackupsruns) | **GET** /api/v1/admin/backups/runs | List runs
*BackupsApi* | [**restore**](docs/BackupsApi.md#restoreoperation) | **POST** /api/v1/admin/backups/restore | Restore
*BackupsApi* | [**restoreUpload**](docs/BackupsApi.md#restoreupload) | **POST** /api/v1/admin/backups/restore/upload | Restore upload
*BackupsApi* | [**runManual**](docs/BackupsApi.md#runmanual) | **POST** /api/v1/admin/backups/run | Run manual
*BackupsApi* | [**testDestination**](docs/BackupsApi.md#testdestination) | **POST** /api/v1/admin/backups/destinations/{id}/test | Test destination
*BackupsApi* | [**updateDestination**](docs/BackupsApi.md#updatedestination) | **PATCH** /api/v1/admin/backups/destinations/{id} | Update destination
*BackupsApi* | [**updatePolicy**](docs/BackupsApi.md#updatepolicy) | **PATCH** /api/v1/admin/backups/policies/{id} | Update policy
*CasesApi* | [**bulkCases**](docs/CasesApi.md#bulkcasesoperation) | **POST** /api/v1/projects/{project_id}/cases/bulk | Bulk cases
*CasesApi* | [**cloneCase**](docs/CasesApi.md#clonecase) | **POST** /api/v1/projects/{project_id}/cases/{case_id}/clone | Clone case
*CasesApi* | [**createCase**](docs/CasesApi.md#createcase) | **POST** /api/v1/projects/{project_id}/cases | Create case
*CasesApi* | [**deleteCase**](docs/CasesApi.md#deletecase) | **DELETE** /api/v1/projects/{project_id}/cases/{case_id} | Delete case
*CasesApi* | [**exportCasePdfByIdOrKey**](docs/CasesApi.md#exportcasepdfbyidorkey) | **GET** /api/v1/cases/{id_or_key}/export.pdf | Export case pdf by id or key
*CasesApi* | [**exportCasePdfProject**](docs/CasesApi.md#exportcasepdfproject) | **GET** /api/v1/projects/{project_id}/cases/{id_or_key}/export.pdf | Export case pdf project
*CasesApi* | [**exportCasesBulkHandler**](docs/CasesApi.md#exportcasesbulkhandler) | **POST** /api/v1/projects/{project_id}/cases/export | Export cases bulk handler
*CasesApi* | [**getCase**](docs/CasesApi.md#getcase) | **GET** /api/v1/projects/{project_id}/cases/{case_id} | Get case
*CasesApi* | [**getCaseByKey**](docs/CasesApi.md#getcasebykey) | **GET** /api/v1/cases/by-key/{key} | Get case by key
*CasesApi* | [**getVersion**](docs/CasesApi.md#getversion) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/versions/{version} | Get version
*CasesApi* | [**listCaseResultsById**](docs/CasesApi.md#listcaseresultsbyid) | **GET** /api/v1/cases/{case_id}/results | List case results by id
*CasesApi* | [**listCaseResultsProject**](docs/CasesApi.md#listcaseresultsproject) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/results | List case results project
*CasesApi* | [**listCases**](docs/CasesApi.md#listcases) | **GET** /api/v1/projects/{project_id}/cases | List cases
*CasesApi* | [**listSimilarCases**](docs/CasesApi.md#listsimilarcases) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/similar | List similar cases
*CasesApi* | [**listVersions**](docs/CasesApi.md#listversions) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/versions | List versions
*CasesApi* | [**searchCases**](docs/CasesApi.md#searchcases) | **GET** /api/v1/projects/{project_id}/cases/search | Search cases
*CasesApi* | [**setCustomFields**](docs/CasesApi.md#setcustomfields) | **POST** /api/v1/projects/{project_id}/cases/{case_id}/custom-fields | Set custom fields
*CasesApi* | [**updateCase**](docs/CasesApi.md#updatecase) | **PUT** /api/v1/projects/{project_id}/cases/{case_id} | Update case
*CiApi* | [**createCiConfig**](docs/CiApi.md#createciconfig) | **POST** /api/v1/projects/{project_id}/ci-configs | Create ci config
*CiApi* | [**deleteCiConfig**](docs/CiApi.md#deleteciconfig) | **DELETE** /api/v1/ci-configs/{id} | Delete ci config
*CiApi* | [**dispatchCi**](docs/CiApi.md#dispatchcioperation) | **POST** /api/v1/ci-configs/{id}/dispatch | Dispatch ci
*CiApi* | [**getCiConfig**](docs/CiApi.md#getciconfig) | **GET** /api/v1/ci-configs/{id} | Get ci config
*CiApi* | [**getDispatch**](docs/CiApi.md#getdispatch) | **GET** /api/v1/ci-dispatches/{id} | Get dispatch
*CiApi* | [**listCiConfigs**](docs/CiApi.md#listciconfigs) | **GET** /api/v1/projects/{project_id}/ci-configs | List ci configs
*CiApi* | [**listDispatches**](docs/CiApi.md#listdispatches) | **GET** /api/v1/projects/{project_id}/ci-dispatches | List dispatches
*CiApi* | [**runInCi**](docs/CiApi.md#runincioperation) | **POST** /api/v1/projects/{project_id}/run-in-ci | Run in ci
*CiApi* | [**testCiConfig**](docs/CiApi.md#testciconfig) | **POST** /api/v1/ci-configs/{id}/test | Test ci config
*CiApi* | [**updateCiConfig**](docs/CiApi.md#updateciconfig) | **PUT** /api/v1/ci-configs/{id} | Update ci config
*CiReportApi* | [**closeCiRun**](docs/CiReportApi.md#closecirunoperation) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/close | Close ci run
*CiReportApi* | [**createCiToken**](docs/CiReportApi.md#createcitoken) | **POST** /api/v1/projects/{project_id}/ci-tokens | Create ci token
*CiReportApi* | [**getCiRun**](docs/CiReportApi.md#getcirun) | **GET** /api/v1/projects/{project_id}/ci/runs/{run_id} | Get ci run
*CiReportApi* | [**ingestCiRun**](docs/CiReportApi.md#ingestcirun) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/ingest | Ingest ci run
*CiReportApi* | [**listCiTokens**](docs/CiReportApi.md#listcitokens) | **GET** /api/v1/projects/{project_id}/ci-tokens | List ci tokens
*CiReportApi* | [**openCiRun**](docs/CiReportApi.md#opencirunoperation) | **POST** /api/v1/projects/{project_id}/ci/runs | Open ci run
*CiReportApi* | [**postCiResults**](docs/CiReportApi.md#postciresults) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/results | Post ci results
*CiReportApi* | [**revokeCiToken**](docs/CiReportApi.md#revokecitoken) | **DELETE** /api/v1/projects/{project_id}/ci-tokens/{token_id} | Revoke ci token
*CiReportApi* | [**startCiRun**](docs/CiReportApi.md#startcirunoperation) | **POST** /api/v1/projects/{project_id}/ci/runs/{run_id}/start | Start ci run
*ConfigApi* | [**exportConfig**](docs/ConfigApi.md#exportconfig) | **POST** /api/v1/admin/config/export | Export config
*ConfigApi* | [**importConfig**](docs/ConfigApi.md#importconfig) | **POST** /api/v1/admin/config/import | Import config
*ConfigApi* | [**importPreviewAdminConfig**](docs/ConfigApi.md#importpreviewadminconfig) | **POST** /api/v1/admin/config/import/preview | Import preview
*ConfigurationsApi* | [**createConfiguration**](docs/ConfigurationsApi.md#createconfiguration) | **POST** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations | Create configuration
*ConfigurationsApi* | [**createConfigurationGroup**](docs/ConfigurationsApi.md#createconfigurationgroup) | **POST** /api/v1/projects/{project_id}/configuration-groups | Create configuration group
*ConfigurationsApi* | [**deleteConfiguration**](docs/ConfigurationsApi.md#deleteconfiguration) | **DELETE** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id} | Delete configuration
*ConfigurationsApi* | [**deleteConfigurationGroup**](docs/ConfigurationsApi.md#deleteconfigurationgroup) | **DELETE** /api/v1/projects/{project_id}/configuration-groups/{group_id} | Delete configuration group
*ConfigurationsApi* | [**getConfiguration**](docs/ConfigurationsApi.md#getconfiguration) | **GET** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id} | Get configuration
*ConfigurationsApi* | [**getConfigurationGroup**](docs/ConfigurationsApi.md#getconfigurationgroup) | **GET** /api/v1/projects/{project_id}/configuration-groups/{group_id} | Get configuration group
*ConfigurationsApi* | [**listConfigurationGroups**](docs/ConfigurationsApi.md#listconfigurationgroups) | **GET** /api/v1/projects/{project_id}/configuration-groups | List configuration groups
*ConfigurationsApi* | [**listConfigurations**](docs/ConfigurationsApi.md#listconfigurations) | **GET** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations | List configurations
*ConfigurationsApi* | [**listRunConfigurations**](docs/ConfigurationsApi.md#listrunconfigurations) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/configurations | List run configurations
*ConfigurationsApi* | [**updateConfiguration**](docs/ConfigurationsApi.md#updateconfiguration) | **PUT** /api/v1/projects/{project_id}/configuration-groups/{group_id}/configurations/{configuration_id} | Update configuration
*ConfigurationsApi* | [**updateConfigurationGroup**](docs/ConfigurationsApi.md#updateconfigurationgroup) | **PUT** /api/v1/projects/{project_id}/configuration-groups/{group_id} | Update configuration group
*CustomFieldsApi* | [**addFieldToProject**](docs/CustomFieldsApi.md#addfieldtoproject) | **POST** /api/v1/projects/{project_id}/custom-fields/{field_id}/add | Add field to project
*CustomFieldsApi* | [**adminCreateField**](docs/CustomFieldsApi.md#admincreatefield) | **POST** /api/v1/admin/custom-fields | Admin create field
*CustomFieldsApi* | [**adminDeleteField**](docs/CustomFieldsApi.md#admindeletefield) | **DELETE** /api/v1/admin/custom-fields/{field_id} | Admin delete field
*CustomFieldsApi* | [**adminGetField**](docs/CustomFieldsApi.md#admingetfield) | **GET** /api/v1/admin/custom-fields/{field_id} | Admin get field
*CustomFieldsApi* | [**adminListFields**](docs/CustomFieldsApi.md#adminlistfields) | **GET** /api/v1/admin/custom-fields | Admin list fields
*CustomFieldsApi* | [**adminUpdateField**](docs/CustomFieldsApi.md#adminupdatefield) | **PUT** /api/v1/admin/custom-fields/{field_id} | Admin update field
*CustomFieldsApi* | [**createFieldCompat**](docs/CustomFieldsApi.md#createfieldcompat) | **POST** /api/v1/projects/{project_id}/custom-fields | Create field compat
*CustomFieldsApi* | [**deleteFieldCompat**](docs/CustomFieldsApi.md#deletefieldcompat) | **DELETE** /api/v1/projects/{project_id}/custom-fields/{field_id} | Delete field compat
*CustomFieldsApi* | [**getField**](docs/CustomFieldsApi.md#getfield) | **GET** /api/v1/projects/{project_id}/custom-fields/{field_id} | Get field
*CustomFieldsApi* | [**listAvailable**](docs/CustomFieldsApi.md#listavailable) | **GET** /api/v1/projects/{project_id}/custom-fields/available | List available
*CustomFieldsApi* | [**listFields**](docs/CustomFieldsApi.md#listfields) | **GET** /api/v1/projects/{project_id}/custom-fields | List fields
*CustomFieldsApi* | [**updateFieldCompat**](docs/CustomFieldsApi.md#updatefieldcompat) | **PUT** /api/v1/projects/{project_id}/custom-fields/{field_id} | Update field compat
*CustomFieldsApi* | [**upsertOverride**](docs/CustomFieldsApi.md#upsertoverride) | **PUT** /api/v1/projects/{project_id}/custom-fields/{field_id}/override | Upsert override
*DatasetsApi* | [**bindCaseDataset**](docs/DatasetsApi.md#bindcasedataset) | **PUT** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Bind case dataset
*DatasetsApi* | [**createDataset**](docs/DatasetsApi.md#createdataset) | **POST** /api/v1/projects/{project_id}/datasets | Create dataset
*DatasetsApi* | [**deleteDataset**](docs/DatasetsApi.md#deletedataset) | **DELETE** /api/v1/projects/{project_id}/datasets/{dataset_id} | Delete dataset
*DatasetsApi* | [**getCaseDataset**](docs/DatasetsApi.md#getcasedataset) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Get case dataset
*DatasetsApi* | [**getDataset**](docs/DatasetsApi.md#getdataset) | **GET** /api/v1/projects/{project_id}/datasets/{dataset_id} | Get dataset
*DatasetsApi* | [**listDatasets**](docs/DatasetsApi.md#listdatasets) | **GET** /api/v1/projects/{project_id}/datasets | List datasets
*DatasetsApi* | [**unbindCaseDataset**](docs/DatasetsApi.md#unbindcasedataset) | **DELETE** /api/v1/projects/{project_id}/cases/{case_id}/dataset | Unbind case dataset
*DatasetsApi* | [**updateDataset**](docs/DatasetsApi.md#updatedataset) | **PUT** /api/v1/projects/{project_id}/datasets/{dataset_id} | Update dataset
*DefectsApi* | [**createDefect**](docs/DefectsApi.md#createdefectoperation) | **POST** /api/v1/projects/{project_id}/defects | Create defect
*DefectsApi* | [**getDefect**](docs/DefectsApi.md#getdefect) | **GET** /api/v1/projects/{project_id}/defects/{defect_id} | Get defect
*DefectsApi* | [**linkDefect**](docs/DefectsApi.md#linkdefectoperation) | **POST** /api/v1/projects/{project_id}/defects:link | Link defect
*DefectsApi* | [**listDefects**](docs/DefectsApi.md#listdefects) | **GET** /api/v1/projects/{project_id}/defects | List defects
*DefectsApi* | [**updateDefect**](docs/DefectsApi.md#updatedefectoperation) | **PUT** /api/v1/projects/{project_id}/defects/{defect_id} | Update defect
*DocumentsApi* | [**createProjectDocument**](docs/DocumentsApi.md#createprojectdocument) | **POST** /api/v1/projects/{project_id}/documents | Create project document
*DocumentsApi* | [**deleteProjectDocument**](docs/DocumentsApi.md#deleteprojectdocument) | **DELETE** /api/v1/projects/{project_id}/documents/{document_id} | Delete project document
*DocumentsApi* | [**getProjectDocument**](docs/DocumentsApi.md#getprojectdocument) | **GET** /api/v1/projects/{project_id}/documents/{document_id} | Get project document
*DocumentsApi* | [**listProjectDocuments**](docs/DocumentsApi.md#listprojectdocuments) | **GET** /api/v1/projects/{project_id}/documents | List project documents
*ExecutionsApi* | [**caseExecutions**](docs/ExecutionsApi.md#caseexecutions) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/executions | Case executions
*ExecutionsApi* | [**createCampaign**](docs/ExecutionsApi.md#createcampaign) | **POST** /api/v1/projects/{project_id}/campaigns | Create campaign
*ExecutionsApi* | [**createIteration**](docs/ExecutionsApi.md#createiteration) | **POST** /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations | Create iteration
*ExecutionsApi* | [**createIterationTop**](docs/ExecutionsApi.md#createiterationtop) | **POST** /api/v1/projects/{project_id}/iterations | Create iteration top
*ExecutionsApi* | [**deleteCampaign**](docs/ExecutionsApi.md#deletecampaign) | **DELETE** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Delete campaign
*ExecutionsApi* | [**deleteIteration**](docs/ExecutionsApi.md#deleteiteration) | **DELETE** /api/v1/projects/{project_id}/iterations/{iteration_id} | Delete iteration
*ExecutionsApi* | [**deleteSuiteRun**](docs/ExecutionsApi.md#deletesuiterun) | **DELETE** /api/v1/projects/{project_id}/suites-runs/{run_id} | Delete suite run
*ExecutionsApi* | [**executionsTree**](docs/ExecutionsApi.md#executionstree) | **GET** /api/v1/projects/{project_id}/executions/tree | Executions tree
*ExecutionsApi* | [**getCampaign**](docs/ExecutionsApi.md#getcampaign) | **GET** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Get campaign
*ExecutionsApi* | [**getIteration**](docs/ExecutionsApi.md#getiteration) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id} | Get iteration
*ExecutionsApi* | [**iterationDashboard**](docs/ExecutionsApi.md#iterationdashboard) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/dashboard | Iteration dashboard
*ExecutionsApi* | [**listCampaignIterations**](docs/ExecutionsApi.md#listcampaigniterations) | **GET** /api/v1/projects/{project_id}/campaigns/{campaign_id}/iterations | List campaign iterations
*ExecutionsApi* | [**listCampaigns**](docs/ExecutionsApi.md#listcampaigns) | **GET** /api/v1/projects/{project_id}/campaigns | List campaigns
*ExecutionsApi* | [**listIterationItems**](docs/ExecutionsApi.md#listiterationitems) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/items | List iteration items
*ExecutionsApi* | [**listIterations**](docs/ExecutionsApi.md#listiterations) | **GET** /api/v1/projects/{project_id}/iterations | List iterations
*ExecutionsApi* | [**listSuiteResults**](docs/ExecutionsApi.md#listsuiteresults) | **GET** /api/v1/projects/{project_id}/suites-runs/{run_id}/results | List suite results
*ExecutionsApi* | [**listSuitesProjectsIterationsSuites**](docs/ExecutionsApi.md#listsuitesprojectsiterationssuites) | **GET** /api/v1/projects/{project_id}/iterations/{iteration_id}/suites | List suites
*ExecutionsApi* | [**rerunSuite**](docs/ExecutionsApi.md#rerunsuite) | **POST** /api/v1/projects/{project_id}/suites-runs/{run_id} | Rerun suite
*ExecutionsApi* | [**updateCampaign**](docs/ExecutionsApi.md#updatecampaign) | **PUT** /api/v1/projects/{project_id}/campaigns/{campaign_id} | Update campaign
*ExecutionsApi* | [**updateIteration**](docs/ExecutionsApi.md#updateiteration) | **PUT** /api/v1/projects/{project_id}/iterations/{iteration_id} | Update iteration
*ImportsApi* | [**listImporters**](docs/ImportsApi.md#listimporters) | **GET** /api/v1/importers | List importers
*ImportsApi* | [**previewImport**](docs/ImportsApi.md#previewimport) | **POST** /api/v1/projects/{project_id}/imports:preview | Preview import
*ImportsApi* | [**runImport**](docs/ImportsApi.md#runimport) | **POST** /api/v1/projects/{project_id}/imports | Run import
*IngestApi* | [**bulkResults**](docs/IngestApi.md#bulkresultsoperation) | **POST** /api/v1/runs/{id}/results:bulk | Bulk results
*IngestApi* | [**ingest**](docs/IngestApi.md#ingestoperation) | **POST** /api/v1/runs/{id}/ingest | Ingest
*IngestApi* | [**pipelineIngest**](docs/IngestApi.md#pipelineingestoperation) | **POST** /api/v1/projects/{project_id}/ingest | Pipeline ingest
*IntegrationsApi* | [**createIntegrationProjectsIntegrations**](docs/IntegrationsApi.md#createintegrationprojectsintegrations) | **POST** /api/v1/projects/{project_id}/integrations | Create integration
*IntegrationsApi* | [**deleteIntegrationProjectsIntegrations**](docs/IntegrationsApi.md#deleteintegrationprojectsintegrations) | **DELETE** /api/v1/projects/{project_id}/integrations/{id} | Delete integration
*IntegrationsApi* | [**getIntegration**](docs/IntegrationsApi.md#getintegration) | **GET** /api/v1/projects/{project_id}/integrations/{id} | Get integration
*IntegrationsApi* | [**importRemoteRequirements**](docs/IntegrationsApi.md#importremoterequirements) | **POST** /api/v1/projects/{project_id}/integrations/{id}/requirements:import | Import remote requirements
*IntegrationsApi* | [**listIntegrationsProjectsIntegrations**](docs/IntegrationsApi.md#listintegrationsprojectsintegrations) | **GET** /api/v1/projects/{project_id}/integrations | List integrations
*IntegrationsApi* | [**searchRemoteRequirements**](docs/IntegrationsApi.md#searchremoterequirements) | **GET** /api/v1/projects/{project_id}/integrations/{id}/requirements:search | Search remote requirements
*IntegrationsApi* | [**updateIntegration**](docs/IntegrationsApi.md#updateintegration) | **PUT** /api/v1/projects/{project_id}/integrations/{id} | Update integration
*JobsApi* | [**getJobJobs**](docs/JobsApi.md#getjobjobs) | **GET** /api/v1/jobs/{id} | Get job
*LlmApi* | [**askTests**](docs/LlmApi.md#asktestsoperation) | **POST** /api/v1/projects/{project_id}/llm/ask | Ask tests
*LlmApi* | [**bulkReviewQueue**](docs/LlmApi.md#bulkreviewqueue) | **POST** /api/v1/projects/{project_id}/llm/review-queue/bulk | Bulk review queue
*LlmApi* | [**chatConfirm**](docs/LlmApi.md#chatconfirmoperation) | **POST** /api/v1/projects/{project_id}/llm/chat/confirm | Chat confirm
*LlmApi* | [**chatPropose**](docs/LlmApi.md#chatproposeoperation) | **POST** /api/v1/projects/{project_id}/llm/chat | Chat propose
*LlmApi* | [**contextPreview**](docs/LlmApi.md#contextpreview) | **POST** /api/v1/projects/{project_id}/llm/context-preview | Context preview
*LlmApi* | [**createConfig**](docs/LlmApi.md#createconfig) | **POST** /api/v1/projects/{project_id}/llm/configs | Create config
*LlmApi* | [**createContextPreset**](docs/LlmApi.md#createcontextpreset) | **POST** /api/v1/projects/{project_id}/llm/context-presets | Create context preset
*LlmApi* | [**deleteConfig**](docs/LlmApi.md#deleteconfig) | **DELETE** /api/v1/projects/{project_id}/llm/configs/{config_id} | Delete config
*LlmApi* | [**deleteContextPreset**](docs/LlmApi.md#deletecontextpreset) | **DELETE** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Delete context preset
*LlmApi* | [**diffPreview**](docs/LlmApi.md#diffpreviewoperation) | **POST** /api/v1/projects/{project_id}/llm/diff-preview | Diff preview
*LlmApi* | [**generateCases**](docs/LlmApi.md#generatecasesoperation) | **POST** /api/v1/projects/{project_id}/llm/generate-cases | Generate cases
*LlmApi* | [**generateCasesFromDiff**](docs/LlmApi.md#generatecasesfromdiffoperation) | **POST** /api/v1/projects/{project_id}/llm/generate-cases-from-diff | Generate cases from diff
*LlmApi* | [**generateCode**](docs/LlmApi.md#generatecodeoperation) | **POST** /api/v1/projects/{project_id}/llm/generate-code | Generate code
*LlmApi* | [**getConfig**](docs/LlmApi.md#getconfig) | **GET** /api/v1/projects/{project_id}/llm/configs/{config_id} | Get config
*LlmApi* | [**getContextPreset**](docs/LlmApi.md#getcontextpreset) | **GET** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Get context preset
*LlmApi* | [**listChatTools**](docs/LlmApi.md#listchattools) | **GET** /api/v1/llm/chat-tools | List chat tools
*LlmApi* | [**listConfigs**](docs/LlmApi.md#listconfigs) | **GET** /api/v1/projects/{project_id}/llm/configs | List configs
*LlmApi* | [**listContextPresets**](docs/LlmApi.md#listcontextpresets) | **GET** /api/v1/projects/{project_id}/llm/context-presets | List context presets
*LlmApi* | [**listProviderKinds**](docs/LlmApi.md#listproviderkinds) | **GET** /api/v1/llm/providers | List provider kinds
*LlmApi* | [**listReviewQueue**](docs/LlmApi.md#listreviewqueue) | **GET** /api/v1/projects/{project_id}/llm/review-queue | List review queue
*LlmApi* | [**updateConfig**](docs/LlmApi.md#updateconfig) | **PUT** /api/v1/projects/{project_id}/llm/configs/{config_id} | Update config
*LlmApi* | [**updateContextPreset**](docs/LlmApi.md#updatecontextpreset) | **PUT** /api/v1/projects/{project_id}/llm/context-presets/{preset_id} | Update context preset
*MembershipsApi* | [**deleteMembership**](docs/MembershipsApi.md#deletemembership) | **DELETE** /api/v1/projects/{project_id}/memberships/{membership_id} | Delete membership
*MembershipsApi* | [**listMemberships**](docs/MembershipsApi.md#listmemberships) | **GET** /api/v1/projects/{project_id}/memberships | List memberships
*MembershipsApi* | [**updateMembership**](docs/MembershipsApi.md#updatemembership) | **PUT** /api/v1/projects/{project_id}/memberships/{membership_id} | Update membership
*MembershipsApi* | [**upsertMembership**](docs/MembershipsApi.md#upsertmembership) | **POST** /api/v1/projects/{project_id}/memberships | Upsert membership
*MilestonesApi* | [**createMilestone**](docs/MilestonesApi.md#createmilestone) | **POST** /api/v1/projects/{project_id}/milestones | Create milestone
*MilestonesApi* | [**deleteMilestone**](docs/MilestonesApi.md#deletemilestone) | **DELETE** /api/v1/projects/{project_id}/milestones/{milestone_id} | Delete milestone
*MilestonesApi* | [**getMilestone**](docs/MilestonesApi.md#getmilestone) | **GET** /api/v1/projects/{project_id}/milestones/{milestone_id} | Get milestone
*MilestonesApi* | [**getMilestoneReport**](docs/MilestonesApi.md#getmilestonereport) | **GET** /api/v1/projects/{project_id}/milestones/{milestone_id}/report | Get milestone report
*MilestonesApi* | [**listMilestones**](docs/MilestonesApi.md#listmilestones) | **GET** /api/v1/projects/{project_id}/milestones | List milestones
*MilestonesApi* | [**updateMilestone**](docs/MilestonesApi.md#updatemilestone) | **PUT** /api/v1/projects/{project_id}/milestones/{milestone_id} | Update milestone
*OptionListsApi* | [**createItem**](docs/OptionListsApi.md#createitem) | **POST** /api/v1/admin/lists/{id}/items | Create item
*OptionListsApi* | [**createList**](docs/OptionListsApi.md#createlist) | **POST** /api/v1/admin/lists | Create list
*OptionListsApi* | [**deleteItem**](docs/OptionListsApi.md#deleteitem) | **DELETE** /api/v1/admin/lists/{id}/items/{item_id} | Delete item
*OptionListsApi* | [**deleteList**](docs/OptionListsApi.md#deletelist) | **DELETE** /api/v1/admin/lists/{id} | Delete list
*OptionListsApi* | [**getList**](docs/OptionListsApi.md#getlist) | **GET** /api/v1/admin/lists/{id} | Get list
*OptionListsApi* | [**listLists**](docs/OptionListsApi.md#listlists) | **GET** /api/v1/admin/lists | List lists
*OptionListsApi* | [**reorderItems**](docs/OptionListsApi.md#reorderitems) | **PUT** /api/v1/admin/lists/{id}/items/reorder | Reorder items
*OptionListsApi* | [**updateItem**](docs/OptionListsApi.md#updateitem) | **PUT** /api/v1/admin/lists/{id}/items/{item_id} | Update item
*OptionListsApi* | [**updateList**](docs/OptionListsApi.md#updatelist) | **PUT** /api/v1/admin/lists/{id} | Update list
*OutboundWebhooksApi* | [**createEndpoint**](docs/OutboundWebhooksApi.md#createendpoint) | **POST** /api/v1/projects/{project_id}/outbound-webhooks | Create endpoint
*OutboundWebhooksApi* | [**deleteEndpoint**](docs/OutboundWebhooksApi.md#deleteendpoint) | **DELETE** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Delete endpoint
*OutboundWebhooksApi* | [**getEndpoint**](docs/OutboundWebhooksApi.md#getendpoint) | **GET** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Get endpoint
*OutboundWebhooksApi* | [**listDeliveries**](docs/OutboundWebhooksApi.md#listdeliveries) | **GET** /api/v1/projects/{project_id}/outbound-webhooks/{id}/deliveries | List deliveries
*OutboundWebhooksApi* | [**listEndpoints**](docs/OutboundWebhooksApi.md#listendpoints) | **GET** /api/v1/projects/{project_id}/outbound-webhooks | List endpoints
*OutboundWebhooksApi* | [**redeliverDelivery**](docs/OutboundWebhooksApi.md#redeliverdelivery) | **POST** /api/v1/projects/{project_id}/outbound-webhooks/deliveries/{delivery_id}/redeliver | Redeliver delivery
*OutboundWebhooksApi* | [**testEndpoint**](docs/OutboundWebhooksApi.md#testendpoint) | **POST** /api/v1/projects/{project_id}/outbound-webhooks/{id}/test | Test endpoint
*OutboundWebhooksApi* | [**updateEndpoint**](docs/OutboundWebhooksApi.md#updateendpoint) | **PUT** /api/v1/projects/{project_id}/outbound-webhooks/{id} | Update endpoint
*PlansApi* | [**createPlan**](docs/PlansApi.md#createplan) | **POST** /api/v1/projects/{project_id}/plans | Create plan
*PlansApi* | [**deletePlan**](docs/PlansApi.md#deleteplan) | **DELETE** /api/v1/projects/{project_id}/plans/{plan_id} | Delete plan
*PlansApi* | [**getPlan**](docs/PlansApi.md#getplan) | **GET** /api/v1/projects/{project_id}/plans/{plan_id} | Get plan
*PlansApi* | [**listPlans**](docs/PlansApi.md#listplans) | **GET** /api/v1/projects/{project_id}/plans | List plans
*PlansApi* | [**updatePlan**](docs/PlansApi.md#updateplan) | **PUT** /api/v1/projects/{project_id}/plans/{plan_id} | Update plan
*PreferencesApi* | [**deleteCaseListColumns**](docs/PreferencesApi.md#deletecaselistcolumns) | **DELETE** /api/v1/projects/{project_id}/preferences/case-list-columns | Delete case list columns
*PreferencesApi* | [**getCaseListColumns**](docs/PreferencesApi.md#getcaselistcolumns) | **GET** /api/v1/projects/{project_id}/preferences/case-list-columns | Get case list columns
*PreferencesApi* | [**putCaseListColumns**](docs/PreferencesApi.md#putcaselistcolumns) | **PUT** /api/v1/projects/{project_id}/preferences/case-list-columns | Put case list columns
*ProjectsApi* | [**createProject**](docs/ProjectsApi.md#createproject) | **POST** /api/v1/projects | Create project
*ProjectsApi* | [**deleteProject**](docs/ProjectsApi.md#deleteproject) | **DELETE** /api/v1/projects/{id} | Delete project
*ProjectsApi* | [**getProject**](docs/ProjectsApi.md#getproject) | **GET** /api/v1/projects/{id} | Get project
*ProjectsApi* | [**listProjects**](docs/ProjectsApi.md#listprojects) | **GET** /api/v1/projects | List projects
*ProjectsApi* | [**updateProject**](docs/ProjectsApi.md#updateproject) | **PUT** /api/v1/projects/{id} | Update project
*ReportsApi* | [**coverage**](docs/ReportsApi.md#coverage) | **GET** /api/v1/projects/{project_id}/reports/coverage | Coverage
*ReportsApi* | [**coverageDetail**](docs/ReportsApi.md#coveragedetail) | **GET** /api/v1/projects/{project_id}/reports/coverage/detail | Coverage detail
*ReportsApi* | [**exportReport**](docs/ReportsApi.md#exportreport) | **GET** /api/v1/projects/{project_id}/reports/export | Export report
*ReportsApi* | [**flaky**](docs/ReportsApi.md#flaky) | **GET** /api/v1/projects/{project_id}/reports/flaky | Flaky
*ReportsApi* | [**projectDashboard**](docs/ReportsApi.md#projectdashboard) | **GET** /api/v1/projects/{project_id}/reports/dashboard | Project dashboard
*ReportsApi* | [**runCaseExpand**](docs/ReportsApi.md#runcaseexpand) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/cases/{case_id} | Run case expand
*ReportsApi* | [**runCaseResults**](docs/ReportsApi.md#runcaseresults) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/results | Run case results
*ReportsApi* | [**runGroups**](docs/ReportsApi.md#rungroups) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/groups | Run groups
*ReportsApi* | [**runReportDetail**](docs/ReportsApi.md#runreportdetail) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id} | Run report detail
*ReportsApi* | [**runSummary**](docs/ReportsApi.md#runsummary) | **GET** /api/v1/projects/{project_id}/reports/runs/{run_id}/summary | Run summary
*ReportsApi* | [**trends**](docs/ReportsApi.md#trends) | **GET** /api/v1/projects/{project_id}/reports/trends | Trends
*RequirementsApi* | [**createRequirement**](docs/RequirementsApi.md#createrequirement) | **POST** /api/v1/projects/{project_id}/requirements | Create requirement
*RequirementsApi* | [**createRequirementFolder**](docs/RequirementsApi.md#createrequirementfolder) | **POST** /api/v1/projects/{project_id}/requirement-folders | Create requirement folder
*RequirementsApi* | [**deleteRequirement**](docs/RequirementsApi.md#deleterequirement) | **DELETE** /api/v1/projects/{project_id}/requirements/{id} | Delete requirement
*RequirementsApi* | [**deleteRequirementFolder**](docs/RequirementsApi.md#deleterequirementfolder) | **DELETE** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Delete requirement folder
*RequirementsApi* | [**getRequirement**](docs/RequirementsApi.md#getrequirement) | **GET** /api/v1/projects/{project_id}/requirements/{id} | Get requirement
*RequirementsApi* | [**getRequirementFolder**](docs/RequirementsApi.md#getrequirementfolder) | **GET** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Get requirement folder
*RequirementsApi* | [**linkCase**](docs/RequirementsApi.md#linkcase) | **POST** /api/v1/projects/{project_id}/requirements:link | Link case
*RequirementsApi* | [**listCaseRequirements**](docs/RequirementsApi.md#listcaserequirements) | **GET** /api/v1/projects/{project_id}/cases/{case_id}/requirements | List case requirements
*RequirementsApi* | [**listRequirementFolders**](docs/RequirementsApi.md#listrequirementfolders) | **GET** /api/v1/projects/{project_id}/requirement-folders | List requirement folders
*RequirementsApi* | [**listRequirements**](docs/RequirementsApi.md#listrequirements) | **GET** /api/v1/projects/{project_id}/requirements | List requirements
*RequirementsApi* | [**setRequirementCustomFields**](docs/RequirementsApi.md#setrequirementcustomfields) | **POST** /api/v1/projects/{project_id}/requirements/{id}/custom-fields | Set requirement custom fields
*RequirementsApi* | [**unlinkCase**](docs/RequirementsApi.md#unlinkcase) | **POST** /api/v1/projects/{project_id}/requirements:unlink | Unlink case
*RequirementsApi* | [**updateRequirement**](docs/RequirementsApi.md#updaterequirement) | **PUT** /api/v1/projects/{project_id}/requirements/{id} | Update requirement
*RequirementsApi* | [**updateRequirementFolder**](docs/RequirementsApi.md#updaterequirementfolder) | **PUT** /api/v1/projects/{project_id}/requirement-folders/{folder_id} | Update requirement folder
*RunsApi* | [**abandonRun**](docs/RunsApi.md#abandonrunoperation) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/abandon | Abandon run
*RunsApi* | [**createResult**](docs/RunsApi.md#createresult) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/results/execute | Create result
*RunsApi* | [**createRun**](docs/RunsApi.md#createrun) | **POST** /api/v1/projects/{project_id}/runs | Create run
*RunsApi* | [**deleteRun**](docs/RunsApi.md#deleterun) | **DELETE** /api/v1/projects/{project_id}/runs/{run_id} | Delete run
*RunsApi* | [**deleteRunById**](docs/RunsApi.md#deleterunbyid) | **DELETE** /api/v1/runs/{id} | Delete run by id
*RunsApi* | [**getRunById**](docs/RunsApi.md#getrunbyid) | **GET** /api/v1/runs/{id} | Get run by id
*RunsApi* | [**getRunItem**](docs/RunsApi.md#getrunitem) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id} | Get run item
*RunsApi* | [**getRunProjectsRuns**](docs/RunsApi.md#getrunprojectsruns) | **GET** /api/v1/projects/{project_id}/runs/{run_id} | Get run
*RunsApi* | [**ingestResults**](docs/RunsApi.md#ingestresults) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/results | Ingest results
*RunsApi* | [**listResults**](docs/RunsApi.md#listresults) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/results | List results
*RunsApi* | [**listResultsById**](docs/RunsApi.md#listresultsbyid) | **GET** /api/v1/runs/{id}/results | List results by id
*RunsApi* | [**listRunItemResults**](docs/RunsApi.md#listrunitemresults) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id}/results | List run item results
*RunsApi* | [**listRunItems**](docs/RunsApi.md#listrunitems) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/items | List run items
*RunsApi* | [**listRunResultsHistoryEndpoint**](docs/RunsApi.md#listrunresultshistoryendpoint) | **GET** /api/v1/projects/{project_id}/runs/{run_id}/results/history | List run results history endpoint
*RunsApi* | [**listRunsProjectsRuns**](docs/RunsApi.md#listrunsprojectsruns) | **GET** /api/v1/projects/{project_id}/runs | List runs
*RunsApi* | [**triggerRun**](docs/RunsApi.md#triggerrun) | **POST** /api/v1/projects/{project_id}/runs/{run_id}/trigger | Trigger run
*RunsApi* | [**updateRun**](docs/RunsApi.md#updaterun) | **PUT** /api/v1/projects/{project_id}/runs/{run_id} | Update run
*RunsApi* | [**updateRunById**](docs/RunsApi.md#updaterunbyid) | **PUT** /api/v1/runs/{id} | Update run by id
*RunsApi* | [**updateRunItem**](docs/RunsApi.md#updaterunitem) | **PUT** /api/v1/projects/{project_id}/runs/{run_id}/items/{item_id} | Update run item
*SharedStepsApi* | [**createSharedStep**](docs/SharedStepsApi.md#createsharedstep) | **POST** /api/v1/projects/{project_id}/shared-steps | Create shared step
*SharedStepsApi* | [**deleteSharedStep**](docs/SharedStepsApi.md#deletesharedstep) | **DELETE** /api/v1/projects/{project_id}/shared-steps/{shared_step_id} | Delete shared step
*SharedStepsApi* | [**getSharedStep**](docs/SharedStepsApi.md#getsharedstep) | **GET** /api/v1/projects/{project_id}/shared-steps/{shared_step_id} | Get shared step
*SharedStepsApi* | [**listSharedSteps**](docs/SharedStepsApi.md#listsharedsteps) | **GET** /api/v1/projects/{project_id}/shared-steps | List shared steps
*SharedStepsApi* | [**updateSharedStep**](docs/SharedStepsApi.md#updatesharedstep) | **PUT** /api/v1/projects/{project_id}/shared-steps/{shared_step_id} | Update shared step
*SuitesApi* | [**createSuite**](docs/SuitesApi.md#createsuite) | **POST** /api/v1/projects/{project_id}/suites | Create suite
*SuitesApi* | [**deleteSuite**](docs/SuitesApi.md#deletesuite) | **DELETE** /api/v1/projects/{project_id}/suites/{suite_id} | Delete suite
*SuitesApi* | [**getSuite**](docs/SuitesApi.md#getsuite) | **GET** /api/v1/projects/{project_id}/suites/{suite_id} | Get suite
*SuitesApi* | [**listSuitesProjectsSuites**](docs/SuitesApi.md#listsuitesprojectssuites) | **GET** /api/v1/projects/{project_id}/suites | List suites
*SuitesApi* | [**updateSuite**](docs/SuitesApi.md#updatesuite) | **PUT** /api/v1/projects/{project_id}/suites/{suite_id} | Update suite
*SystemApi* | [**docsHtml**](docs/SystemApi.md#docshtml) | **GET** /api/docs | Docs html
*SystemApi* | [**health**](docs/SystemApi.md#health) | **GET** /health | Health
*SystemApi* | [**openapiJson**](docs/SystemApi.md#openapijson) | **GET** /api/openapi.json | Openapi json
*SystemApi* | [**ready**](docs/SystemApi.md#ready) | **GET** /ready | Ready
*SystemApi* | [**scalarJs**](docs/SystemApi.md#scalarjs) | **GET** /api/docs/assets/scalar.js | Scalar js
*TagsApi* | [**createTag**](docs/TagsApi.md#createtag) | **POST** /api/v1/projects/{project_id}/tags | Create tag
*TagsApi* | [**deleteTag**](docs/TagsApi.md#deletetag) | **DELETE** /api/v1/projects/{project_id}/tags/{tag_id} | Delete tag
*TagsApi* | [**getTag**](docs/TagsApi.md#gettag) | **GET** /api/v1/projects/{project_id}/tags/{tag_id} | Get tag
*TagsApi* | [**listTags**](docs/TagsApi.md#listtags) | **GET** /api/v1/projects/{project_id}/tags | List tags
*TagsApi* | [**updateTag**](docs/TagsApi.md#updatetag) | **PUT** /api/v1/projects/{project_id}/tags/{tag_id} | Update tag
*TokensApi* | [**createToken**](docs/TokensApi.md#createtoken) | **POST** /api/v1/tokens | Create token
*TokensApi* | [**listTokens**](docs/TokensApi.md#listtokens) | **GET** /api/v1/tokens | List tokens
*TokensApi* | [**revokeToken**](docs/TokensApi.md#revoketoken) | **DELETE** /api/v1/tokens/{id} | Revoke token
*UsersApi* | [**createUser**](docs/UsersApi.md#createuseroperation) | **POST** /api/v1/users | Create user
*UsersApi* | [**deleteUser**](docs/UsersApi.md#deleteuser) | **DELETE** /api/v1/users/{id} | Delete user
*UsersApi* | [**getUser**](docs/UsersApi.md#getuser) | **GET** /api/v1/users/{id} | Get user
*UsersApi* | [**listUsers**](docs/UsersApi.md#listusers) | **GET** /api/v1/users | List users
*UsersApi* | [**updateUser**](docs/UsersApi.md#updateuseroperation) | **PUT** /api/v1/users/{id} | Update user
*WebhooksApi* | [**automationRepoWebhook**](docs/WebhooksApi.md#automationrepowebhook) | **POST** /api/v1/webhooks/automation-repos/{repo_id} | Automation repo webhook
*WebhooksApi* | [**forgejoWebhook**](docs/WebhooksApi.md#forgejowebhook) | **POST** /api/v1/webhooks/forgejo | Forgejo webhook
*WebhooksApi* | [**forgejoWebhookForConfig**](docs/WebhooksApi.md#forgejowebhookforconfig) | **POST** /api/v1/webhooks/forgejo/{config_id} | Forgejo webhook for config
*WebhooksApi* | [**giteaWebhook**](docs/WebhooksApi.md#giteawebhook) | **POST** /api/v1/webhooks/gitea | Gitea webhook
*WebhooksApi* | [**giteaWebhookForConfig**](docs/WebhooksApi.md#giteawebhookforconfig) | **POST** /api/v1/webhooks/gitea/{config_id} | Gitea webhook for config
*WebhooksApi* | [**githubWebhook**](docs/WebhooksApi.md#githubwebhook) | **POST** /api/v1/webhooks/github | Github webhook
*WebhooksApi* | [**githubWebhookForConfig**](docs/WebhooksApi.md#githubwebhookforconfig) | **POST** /api/v1/webhooks/github/{config_id} | Github webhook for config
*WebhooksApi* | [**gitlabWebhook**](docs/WebhooksApi.md#gitlabwebhook) | **POST** /api/v1/webhooks/gitlab | Gitlab webhook
*WebhooksApi* | [**gitlabWebhookForConfig**](docs/WebhooksApi.md#gitlabwebhookforconfig) | **POST** /api/v1/webhooks/gitlab/{config_id} | Gitlab webhook for config


### Models

- [AbandonRunRequest](docs/AbandonRunRequest.md)
- [AddFieldToProject](docs/AddFieldToProject.md)
- [ApiTokenPublic](docs/ApiTokenPublic.md)
- [ApplyRollbackRequest](docs/ApplyRollbackRequest.md)
- [ApplyUpdateRequest](docs/ApplyUpdateRequest.md)
- [ApplyUpdateResponse](docs/ApplyUpdateResponse.md)
- [AskTestsRequest](docs/AskTestsRequest.md)
- [AskTestsResponse](docs/AskTestsResponse.md)
- [AttachmentMeta](docs/AttachmentMeta.md)
- [AuditEvent](docs/AuditEvent.md)
- [AuthResponse](docs/AuthResponse.md)
- [AuthStatus](docs/AuthStatus.md)
- [AutoCreatedCaseSummary](docs/AutoCreatedCaseSummary.md)
- [AutomatedSuite](docs/AutomatedSuite.md)
- [AutomatedSuitesQuery](docs/AutomatedSuitesQuery.md)
- [AutomationRepoBranch](docs/AutomationRepoBranch.md)
- [AutomationRepoBranchesResponse](docs/AutomationRepoBranchesResponse.md)
- [AutomationRepoIndexResult](docs/AutomationRepoIndexResult.md)
- [AutomationRepoPublic](docs/AutomationRepoPublic.md)
- [AutomationRepoTestResult](docs/AutomationRepoTestResult.md)
- [BackupDestination](docs/BackupDestination.md)
- [BackupFieldMapping](docs/BackupFieldMapping.md)
- [BackupPolicy](docs/BackupPolicy.md)
- [BackupRun](docs/BackupRun.md)
- [BackupTestResult](docs/BackupTestResult.md)
- [BindCaseDataset](docs/BindCaseDataset.md)
- [BootstrapRequest](docs/BootstrapRequest.md)
- [BulkCasesRequest](docs/BulkCasesRequest.md)
- [BulkCasesResponse](docs/BulkCasesResponse.md)
- [BulkExportRequest](docs/BulkExportRequest.md)
- [BulkIngestResults](docs/BulkIngestResults.md)
- [BulkResultItem](docs/BulkResultItem.md)
- [BulkResultsRequest](docs/BulkResultsRequest.md)
- [BulkResultsResponse](docs/BulkResultsResponse.md)
- [Campaign](docs/Campaign.md)
- [CaseDatasetBinding](docs/CaseDatasetBinding.md)
- [CaseExecutionHistoryItem](docs/CaseExecutionHistoryItem.md)
- [CaseExecutionHistoryPage](docs/CaseExecutionHistoryPage.md)
- [CaseFieldDiff](docs/CaseFieldDiff.md)
- [CaseGenerationSource](docs/CaseGenerationSource.md)
- [CaseListColumnPref](docs/CaseListColumnPref.md)
- [CaseListColumnsConfig](docs/CaseListColumnsConfig.md)
- [CaseRequirementLink](docs/CaseRequirementLink.md)
- [CaseResultsPage](docs/CaseResultsPage.md)
- [CaseResultsSummary](docs/CaseResultsSummary.md)
- [CaseVersion](docs/CaseVersion.md)
- [CaseVersionSummary](docs/CaseVersionSummary.md)
- [ChangePasswordRequest](docs/ChangePasswordRequest.md)
- [ChatConfirmRequest](docs/ChatConfirmRequest.md)
- [ChatConfirmResponse](docs/ChatConfirmResponse.md)
- [ChatCreationEventPublic](docs/ChatCreationEventPublic.md)
- [ChatMessage](docs/ChatMessage.md)
- [ChatPlacement](docs/ChatPlacement.md)
- [ChatProposal](docs/ChatProposal.md)
- [ChatProposeRequest](docs/ChatProposeRequest.md)
- [ChatProposeResponse](docs/ChatProposeResponse.md)
- [ChatResponseKind](docs/ChatResponseKind.md)
- [CiConfig](docs/CiConfig.md)
- [CiConfigPublic](docs/CiConfigPublic.md)
- [CiConfigTestResult](docs/CiConfigTestResult.md)
- [CiDispatch](docs/CiDispatch.md)
- [CiRunResultsResponse](docs/CiRunResultsResponse.md)
- [CiUnmatchedPolicy](docs/CiUnmatchedPolicy.md)
- [CloneCase](docs/CloneCase.md)
- [CloseCiRunRequest](docs/CloseCiRunRequest.md)
- [CompleteSetupRequest](docs/CompleteSetupRequest.md)
- [ConfigAutomationRepo](docs/ConfigAutomationRepo.md)
- [ConfigBundle](docs/ConfigBundle.md)
- [ConfigChangeItem](docs/ConfigChangeItem.md)
- [ConfigCustomField](docs/ConfigCustomField.md)
- [ConfigDataSection](docs/ConfigDataSection.md)
- [ConfigExportRequest](docs/ConfigExportRequest.md)
- [ConfigFolder](docs/ConfigFolder.md)
- [ConfigImportPreview](docs/ConfigImportPreview.md)
- [ConfigImportRequest](docs/ConfigImportRequest.md)
- [ConfigInstanceSection](docs/ConfigInstanceSection.md)
- [ConfigIntegration](docs/ConfigIntegration.md)
- [ConfigLlmProvider](docs/ConfigLlmProvider.md)
- [ConfigMembership](docs/ConfigMembership.md)
- [ConfigOptionList](docs/ConfigOptionList.md)
- [ConfigOptionListItem](docs/ConfigOptionListItem.md)
- [ConfigProject](docs/ConfigProject.md)
- [ConfigRolesSection](docs/ConfigRolesSection.md)
- [ConfigSsoProvider](docs/ConfigSsoProvider.md)
- [ConfigurationDetail](docs/ConfigurationDetail.md)
- [ConfigurationGroup](docs/ConfigurationGroup.md)
- [ConfigurationGroupDetail](docs/ConfigurationGroupDetail.md)
- [ConfigurationGroupSummary](docs/ConfigurationGroupSummary.md)
- [ContentArchive](docs/ContentArchive.md)
- [ContentArchiveManifest](docs/ContentArchiveManifest.md)
- [ContentArchiveProject](docs/ContentArchiveProject.md)
- [ContentAttachmentMeta](docs/ContentAttachmentMeta.md)
- [ContentCase](docs/ContentCase.md)
- [ContentCaseVersion](docs/ContentCaseVersion.md)
- [ContentCustomFieldDef](docs/ContentCustomFieldDef.md)
- [ContentFieldValue](docs/ContentFieldValue.md)
- [ContentFolderNode](docs/ContentFolderNode.md)
- [ContentOptionList](docs/ContentOptionList.md)
- [ContentOptionListItem](docs/ContentOptionListItem.md)
- [ContentProjectBundle](docs/ContentProjectBundle.md)
- [ContentRequirement](docs/ContentRequirement.md)
- [ContentStep](docs/ContentStep.md)
- [ContentTag](docs/ContentTag.md)
- [ContentTombstone](docs/ContentTombstone.md)
- [ContextFileRef](docs/ContextFileRef.md)
- [CoverageDetailRow](docs/CoverageDetailRow.md)
- [CoverageLinkedCase](docs/CoverageLinkedCase.md)
- [CreateApiToken](docs/CreateApiToken.md)
- [CreateApiTokenResponse](docs/CreateApiTokenResponse.md)
- [CreateAttachment](docs/CreateAttachment.md)
- [CreateAutomationRepo](docs/CreateAutomationRepo.md)
- [CreateBackupDestination](docs/CreateBackupDestination.md)
- [CreateBackupPolicy](docs/CreateBackupPolicy.md)
- [CreateCampaign](docs/CreateCampaign.md)
- [CreateCase](docs/CreateCase.md)
- [CreateCiConfig](docs/CreateCiConfig.md)
- [CreateConfiguration](docs/CreateConfiguration.md)
- [CreateConfigurationGroup](docs/CreateConfigurationGroup.md)
- [CreateCustomField](docs/CreateCustomField.md)
- [CreateCustomFieldDefinition](docs/CreateCustomFieldDefinition.md)
- [CreateDataset](docs/CreateDataset.md)
- [CreateDatasetParameter](docs/CreateDatasetParameter.md)
- [CreateDatasetRow](docs/CreateDatasetRow.md)
- [CreateDefectRequest](docs/CreateDefectRequest.md)
- [CreateIntegration](docs/CreateIntegration.md)
- [CreateInviteRequest](docs/CreateInviteRequest.md)
- [CreateInviteResponse](docs/CreateInviteResponse.md)
- [CreateIteration](docs/CreateIteration.md)
- [CreateLlmConfig](docs/CreateLlmConfig.md)
- [CreateLlmContextPreset](docs/CreateLlmContextPreset.md)
- [CreateMilestone](docs/CreateMilestone.md)
- [CreateOptionList](docs/CreateOptionList.md)
- [CreateOptionListItem](docs/CreateOptionListItem.md)
- [CreateOutboundWebhook](docs/CreateOutboundWebhook.md)
- [CreateOutboundWebhookResponse](docs/CreateOutboundWebhookResponse.md)
- [CreatePlan](docs/CreatePlan.md)
- [CreateProject](docs/CreateProject.md)
- [CreateProjectCiToken](docs/CreateProjectCiToken.md)
- [CreateProjectCiTokenResponse](docs/CreateProjectCiTokenResponse.md)
- [CreateProjectDocument](docs/CreateProjectDocument.md)
- [CreateRequirement](docs/CreateRequirement.md)
- [CreateRequirementFolder](docs/CreateRequirementFolder.md)
- [CreateResult](docs/CreateResult.md)
- [CreateResultStep](docs/CreateResultStep.md)
- [CreateRun](docs/CreateRun.md)
- [CreateSharedStep](docs/CreateSharedStep.md)
- [CreateSharedStepLine](docs/CreateSharedStepLine.md)
- [CreateStep](docs/CreateStep.md)
- [CreateSuite](docs/CreateSuite.md)
- [CreateTag](docs/CreateTag.md)
- [CreateUserRequest](docs/CreateUserRequest.md)
- [CustomField](docs/CustomField.md)
- [CustomFieldDefinition](docs/CustomFieldDefinition.md)
- [CustomFieldDefinitionDetail](docs/CustomFieldDefinitionDetail.md)
- [CustomFieldProjectOverride](docs/CustomFieldProjectOverride.md)
- [CustomFieldValue](docs/CustomFieldValue.md)
- [Dataset](docs/Dataset.md)
- [DatasetDetail](docs/DatasetDetail.md)
- [DatasetParameter](docs/DatasetParameter.md)
- [DatasetRowView](docs/DatasetRowView.md)
- [DatasetSummary](docs/DatasetSummary.md)
- [Defect](docs/Defect.md)
- [DefectDraft](docs/DefectDraft.md)
- [DefectView](docs/DefectView.md)
- [DeleteRequirementFolderQuery](docs/DeleteRequirementFolderQuery.md)
- [DeleteSuiteQuery](docs/DeleteSuiteQuery.md)
- [DiffCompareResult](docs/DiffCompareResult.md)
- [DiffFileEntry](docs/DiffFileEntry.md)
- [DiffPreviewRequest](docs/DiffPreviewRequest.md)
- [DiffPreviewResponse](docs/DiffPreviewResponse.md)
- [DispatchCiRequest](docs/DispatchCiRequest.md)
- [ExecutionsTreeNode](docs/ExecutionsTreeNode.md)
- [ExportQuery](docs/ExportQuery.md)
- [FieldMapping](docs/FieldMapping.md)
- [FileChecksum](docs/FileChecksum.md)
- [FlakyCase](docs/FlakyCase.md)
- [FlakyQuery](docs/FlakyQuery.md)
- [FlakyReport](docs/FlakyReport.md)
- [FlakyTestSummary](docs/FlakyTestSummary.md)
- [GenerateCasesFromDiffRequest](docs/GenerateCasesFromDiffRequest.md)
- [GenerateCasesFromDiffResponse](docs/GenerateCasesFromDiffResponse.md)
- [GenerateCasesRequest](docs/GenerateCasesRequest.md)
- [GenerateCasesResponse](docs/GenerateCasesResponse.md)
- [GenerateCodeRequest](docs/GenerateCodeRequest.md)
- [GenerateCodeResponse](docs/GenerateCodeResponse.md)
- [GeneratedCaseDraft](docs/GeneratedCaseDraft.md)
- [HealthResponse](docs/HealthResponse.md)
- [ImportCaseDraft](docs/ImportCaseDraft.md)
- [ImportPreview](docs/ImportPreview.md)
- [ImportPreviewRequest](docs/ImportPreviewRequest.md)
- [ImportReport](docs/ImportReport.md)
- [ImportRunRequest](docs/ImportRunRequest.md)
- [ImportStepDraft](docs/ImportStepDraft.md)
- [ImporterInfo](docs/ImporterInfo.md)
- [IngestRequest](docs/IngestRequest.md)
- [IngestResponse](docs/IngestResponse.md)
- [IngestResultItem](docs/IngestResultItem.md)
- [InstanceSettings](docs/InstanceSettings.md)
- [IntegrationPublic](docs/IntegrationPublic.md)
- [IntegrationSetting](docs/IntegrationSetting.md)
- [InvitePublic](docs/InvitePublic.md)
- [Iteration](docs/Iteration.md)
- [IterationDashboard](docs/IterationDashboard.md)
- [IterationItem](docs/IterationItem.md)
- [IterationItemView](docs/IterationItemView.md)
- [IterationStatusCounts](docs/IterationStatusCounts.md)
- [Job](docs/Job.md)
- [LegacyErrorDetail](docs/LegacyErrorDetail.md)
- [LinkCaseRequirement](docs/LinkCaseRequirement.md)
- [LinkDefectRequest](docs/LinkDefectRequest.md)
- [ListBranchesBody](docs/ListBranchesBody.md)
- [ListDefectsQuery](docs/ListDefectsQuery.md)
- [LlmConfigPublic](docs/LlmConfigPublic.md)
- [LlmContextItemKind](docs/LlmContextItemKind.md)
- [LlmContextPreset](docs/LlmContextPreset.md)
- [LlmContextPreviewItem](docs/LlmContextPreviewItem.md)
- [LlmContextPreviewResponse](docs/LlmContextPreviewResponse.md)
- [LlmContextSelection](docs/LlmContextSelection.md)
- [LoginRequest](docs/LoginRequest.md)
- [ManualBackupRequest](docs/ManualBackupRequest.md)
- [Membership](docs/Membership.md)
- [MembershipView](docs/MembershipView.md)
- [Milestone](docs/Milestone.md)
- [MilestoneReport](docs/MilestoneReport.md)
- [ModelConfiguration](docs/ModelConfiguration.md)
- [OpenCiRunRequest](docs/OpenCiRunRequest.md)
- [OpenCiRunResponse](docs/OpenCiRunResponse.md)
- [OptionList](docs/OptionList.md)
- [OptionListDetail](docs/OptionListDetail.md)
- [OptionListItem](docs/OptionListItem.md)
- [OutboundWebhookDeliveryPublic](docs/OutboundWebhookDeliveryPublic.md)
- [OutboundWebhookEndpointPublic](docs/OutboundWebhookEndpointPublic.md)
- [PageAuditEvent](docs/PageAuditEvent.md)
- [PageAuditEventItemsInner](docs/PageAuditEventItemsInner.md)
- [PageAutomatedSuite](docs/PageAutomatedSuite.md)
- [PageAutomatedSuiteItemsInner](docs/PageAutomatedSuiteItemsInner.md)
- [PageOutboundWebhookDeliveryPublic](docs/PageOutboundWebhookDeliveryPublic.md)
- [PageOutboundWebhookDeliveryPublicItemsInner](docs/PageOutboundWebhookDeliveryPublicItemsInner.md)
- [PageReviewQueueItem](docs/PageReviewQueueItem.md)
- [PageReviewQueueItemItemsInner](docs/PageReviewQueueItemItemsInner.md)
- [PageRunItemView](docs/PageRunItemView.md)
- [PageRunItemViewItemsInner](docs/PageRunItemViewItemsInner.md)
- [PageSuiteResultRow](docs/PageSuiteResultRow.md)
- [PageSuiteResultRowItemsInner](docs/PageSuiteResultRowItemsInner.md)
- [PageTestCase](docs/PageTestCase.md)
- [PageTestCaseItemsInner](docs/PageTestCaseItemsInner.md)
- [PageTestCaseListItem](docs/PageTestCaseListItem.md)
- [PageTestCaseListItemItemsInner](docs/PageTestCaseListItemItemsInner.md)
- [PageTestResult](docs/PageTestResult.md)
- [PageTestResultItemsInner](docs/PageTestResultItemsInner.md)
- [PageTestRun](docs/PageTestRun.md)
- [PageTestRunItemsInner](docs/PageTestRunItemsInner.md)
- [PassFailTrends](docs/PassFailTrends.md)
- [PassRatePoint](docs/PassRatePoint.md)
- [PasswordPolicyPublic](docs/PasswordPolicyPublic.md)
- [PipelineIngestRequest](docs/PipelineIngestRequest.md)
- [PipelineIngestResponse](docs/PipelineIngestResponse.md)
- [PlanCaseBinding](docs/PlanCaseBinding.md)
- [ProblemDetails](docs/ProblemDetails.md)
- [Project](docs/Project.md)
- [ProjectCiTokenPublic](docs/ProjectCiTokenPublic.md)
- [ProjectDashboard](docs/ProjectDashboard.md)
- [ProjectDocument](docs/ProjectDocument.md)
- [ProjectRole](docs/ProjectRole.md)
- [ProposedCaseDraft](docs/ProposedCaseDraft.md)
- [ProposedLinkDraft](docs/ProposedLinkDraft.md)
- [ProposedRequirementDraft](docs/ProposedRequirementDraft.md)
- [ProviderKindInfo](docs/ProviderKindInfo.md)
- [ReadyResponse](docs/ReadyResponse.md)
- [RegisterRequest](docs/RegisterRequest.md)
- [RegistrationMode](docs/RegistrationMode.md)
- [RemoteIssue](docs/RemoteIssue.md)
- [RemotePullRequest](docs/RemotePullRequest.md)
- [RemoteRequirement](docs/RemoteRequirement.md)
- [ReorderOptionListItems](docs/ReorderOptionListItems.md)
- [Requirement](docs/Requirement.md)
- [RequirementCoverageDetail](docs/RequirementCoverageDetail.md)
- [RequirementCoverageReport](docs/RequirementCoverageReport.md)
- [RequirementCoverageRow](docs/RequirementCoverageRow.md)
- [RequirementFolder](docs/RequirementFolder.md)
- [RequirementLink](docs/RequirementLink.md)
- [ReseedSampleDataRequest](docs/ReseedSampleDataRequest.md)
- [RestoreConflict](docs/RestoreConflict.md)
- [RestoreCounts](docs/RestoreCounts.md)
- [RestorePreview](docs/RestorePreview.md)
- [RestoreRequest](docs/RestoreRequest.md)
- [ResultStep](docs/ResultStep.md)
- [ReviewQueueBulkItem](docs/ReviewQueueBulkItem.md)
- [ReviewQueueBulkRequest](docs/ReviewQueueBulkRequest.md)
- [ReviewQueueBulkResponse](docs/ReviewQueueBulkResponse.md)
- [ReviewQueueItem](docs/ReviewQueueItem.md)
- [RoleMatrixResponse](docs/RoleMatrixResponse.md)
- [RoleMatrixRow](docs/RoleMatrixRow.md)
- [RollbackPointInfo](docs/RollbackPointInfo.md)
- [RunCaseResultExpand](docs/RunCaseResultExpand.md)
- [RunCaseResultRow](docs/RunCaseResultRow.md)
- [RunCaseResultsPage](docs/RunCaseResultsPage.md)
- [RunConfiguration](docs/RunConfiguration.md)
- [RunConfigurationView](docs/RunConfigurationView.md)
- [RunInCiRequest](docs/RunInCiRequest.md)
- [RunInCiResponse](docs/RunInCiResponse.md)
- [RunItem](docs/RunItem.md)
- [RunItemExecution](docs/RunItemExecution.md)
- [RunItemView](docs/RunItemView.md)
- [RunProgress](docs/RunProgress.md)
- [RunReportDetail](docs/RunReportDetail.md)
- [RunResultAttachment](docs/RunResultAttachment.md)
- [RunResultCommentEntry](docs/RunResultCommentEntry.md)
- [RunResultDefect](docs/RunResultDefect.md)
- [RunResultGroup](docs/RunResultGroup.md)
- [RunResultGroups](docs/RunResultGroups.md)
- [RunResultStepRow](docs/RunResultStepRow.md)
- [RunSummaryReport](docs/RunSummaryReport.md)
- [SampleDataStatus](docs/SampleDataStatus.md)
- [SampleDataSummary](docs/SampleDataSummary.md)
- [SampleProjectInfo](docs/SampleProjectInfo.md)
- [ScopeChangeWarning](docs/ScopeChangeWarning.md)
- [SetCustomFieldValue](docs/SetCustomFieldValue.md)
- [SetProjectDefaultRepo](docs/SetProjectDefaultRepo.md)
- [SetRepoProjects](docs/SetRepoProjects.md)
- [SetupStatus](docs/SetupStatus.md)
- [SharedStep](docs/SharedStep.md)
- [SharedStepDetail](docs/SharedStepDetail.md)
- [SharedStepLine](docs/SharedStepLine.md)
- [SharedStepSummary](docs/SharedStepSummary.md)
- [SimilarCaseNeighbor](docs/SimilarCaseNeighbor.md)
- [SimilarCasesResponse](docs/SimilarCasesResponse.md)
- [SlowTestSummary](docs/SlowTestSummary.md)
- [SsoProviderAdmin](docs/SsoProviderAdmin.md)
- [SsoProviderPublic](docs/SsoProviderPublic.md)
- [StartCiRunRequest](docs/StartCiRunRequest.md)
- [StatusCounts](docs/StatusCounts.md)
- [Suite](docs/Suite.md)
- [SuiteResultRow](docs/SuiteResultRow.md)
- [Tag](docs/Tag.md)
- [TestAutomationRepoBody](docs/TestAutomationRepoBody.md)
- [TestCase](docs/TestCase.md)
- [TestCaseDetail](docs/TestCaseDetail.md)
- [TestCaseListItem](docs/TestCaseListItem.md)
- [TestPlan](docs/TestPlan.md)
- [TestPlanDetail](docs/TestPlanDetail.md)
- [TestResult](docs/TestResult.md)
- [TestResultDetail](docs/TestResultDetail.md)
- [TestResultHistoryItem](docs/TestResultHistoryItem.md)
- [TestRun](docs/TestRun.md)
- [TestRunDetail](docs/TestRunDetail.md)
- [TestStep](docs/TestStep.md)
- [TrendPoint](docs/TrendPoint.md)
- [TrendsQuery](docs/TrendsQuery.md)
- [UpdateAutomationRepo](docs/UpdateAutomationRepo.md)
- [UpdateBackupDestination](docs/UpdateBackupDestination.md)
- [UpdateBackupPolicy](docs/UpdateBackupPolicy.md)
- [UpdateCampaign](docs/UpdateCampaign.md)
- [UpdateCase](docs/UpdateCase.md)
- [UpdateCiConfig](docs/UpdateCiConfig.md)
- [UpdateConfiguration](docs/UpdateConfiguration.md)
- [UpdateConfigurationGroup](docs/UpdateConfigurationGroup.md)
- [UpdateCustomField](docs/UpdateCustomField.md)
- [UpdateCustomFieldDefinition](docs/UpdateCustomFieldDefinition.md)
- [UpdateDataset](docs/UpdateDataset.md)
- [UpdateDefectRequest](docs/UpdateDefectRequest.md)
- [UpdateFieldResponse](docs/UpdateFieldResponse.md)
- [UpdateInstanceSettings](docs/UpdateInstanceSettings.md)
- [UpdateIntegration](docs/UpdateIntegration.md)
- [UpdateIteration](docs/UpdateIteration.md)
- [UpdateJobList](docs/UpdateJobList.md)
- [UpdateJobPublic](docs/UpdateJobPublic.md)
- [UpdateLlmConfig](docs/UpdateLlmConfig.md)
- [UpdateLlmContextPreset](docs/UpdateLlmContextPreset.md)
- [UpdateMeRequest](docs/UpdateMeRequest.md)
- [UpdateMembership](docs/UpdateMembership.md)
- [UpdateMilestone](docs/UpdateMilestone.md)
- [UpdateOptionList](docs/UpdateOptionList.md)
- [UpdateOptionListItem](docs/UpdateOptionListItem.md)
- [UpdateOutboundWebhook](docs/UpdateOutboundWebhook.md)
- [UpdatePlan](docs/UpdatePlan.md)
- [UpdatePreferences](docs/UpdatePreferences.md)
- [UpdatePreferencesRequest](docs/UpdatePreferencesRequest.md)
- [UpdateProject](docs/UpdateProject.md)
- [UpdateRequirement](docs/UpdateRequirement.md)
- [UpdateRequirementFolder](docs/UpdateRequirementFolder.md)
- [UpdateRun](docs/UpdateRun.md)
- [UpdateRunItem](docs/UpdateRunItem.md)
- [UpdateSharedStep](docs/UpdateSharedStep.md)
- [UpdateSsoProviderRequest](docs/UpdateSsoProviderRequest.md)
- [UpdateSuite](docs/UpdateSuite.md)
- [UpdateTag](docs/UpdateTag.md)
- [UpdateUserRequest](docs/UpdateUserRequest.md)
- [UpdatesCapability](docs/UpdatesCapability.md)
- [UpdatesPreferences](docs/UpdatesPreferences.md)
- [UpdatesStatus](docs/UpdatesStatus.md)
- [UpsertAutomationRepo](docs/UpsertAutomationRepo.md)
- [UpsertIntegrationSetting](docs/UpsertIntegrationSetting.md)
- [UpsertMembership](docs/UpsertMembership.md)
- [UpsertProjectFieldOverride](docs/UpsertProjectFieldOverride.md)
- [UserPreferences](docs/UserPreferences.md)
- [UserPublic](docs/UserPublic.md)
- [VersionBackupInfo](docs/VersionBackupInfo.md)
- [VersionBackupList](docs/VersionBackupList.md)
- [VersionBackupRetention](docs/VersionBackupRetention.md)
- [WebhookAck](docs/WebhookAck.md)

### Authorization


Authentication schemes defined for the API:
<a id="bearer_auth"></a>
#### bearer_auth


- **Type**: HTTP Bearer Token authentication (JWT or API token)

## About

This TypeScript SDK client supports the [Fetch API](https://fetch.spec.whatwg.org/)
and is automatically generated by the
[OpenAPI Generator](https://openapi-generator.tech) project:

- API version: `0.6.0`
- Package version: `0.6.0`
- Generator version: `7.28.0`
- Build package: `org.openapitools.codegen.languages.TypeScriptFetchClientCodegen`

The generated npm module supports the following:

- Environments
  * Node.js
  * Webpack
  * Browserify
- Language levels
  * ES5 - you must have a Promises/A+ library installed
  * ES6
- Module systems
  * CommonJS
  * ES6 module system


## Development

### Building

To build the TypeScript source code, you need to have Node.js and npm installed.
After cloning the repository, navigate to the project directory and run:

```bash
npm install
npm run build
```

### Publishing

Once you've built the package, you can publish it to npm:

```bash
npm publish
```

## License

[AGPL-3.0]()
