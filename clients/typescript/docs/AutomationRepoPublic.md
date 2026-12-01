
# AutomationRepoPublic


## Properties

Name | Type
------------ | -------------
`branch` | string
`chunk_count` | number
`ci_workflow_file` | string
`ci_workflow_ref` | string
`commit_sha` | string
`created_at` | Date
`file_count` | number
`has_actions_token` | boolean
`has_token` | boolean
`id` | string
`index_status` | string
`is_default` | boolean
`last_index_error` | string
`last_index_trigger` | string
`last_indexed_at` | Date
`name` | string
`poll_interval_minutes` | number
`project_id` | string
`project_ids` | Array&lt;string&gt;
`provider` | string
`remote_url` | string
`subpath` | string
`updated_at` | Date
`webhook_secret` | string
`webhook_url` | string

## Example

```typescript
import type { AutomationRepoPublic } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "branch": null,
  "chunk_count": null,
  "ci_workflow_file": null,
  "ci_workflow_ref": null,
  "commit_sha": null,
  "created_at": null,
  "file_count": null,
  "has_actions_token": null,
  "has_token": null,
  "id": null,
  "index_status": null,
  "is_default": null,
  "last_index_error": null,
  "last_index_trigger": null,
  "last_indexed_at": null,
  "name": null,
  "poll_interval_minutes": null,
  "project_id": null,
  "project_ids": null,
  "provider": null,
  "remote_url": null,
  "subpath": null,
  "updated_at": null,
  "webhook_secret": null,
  "webhook_url": null,
} satisfies AutomationRepoPublic

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AutomationRepoPublic
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


