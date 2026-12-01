
# TestAutomationRepoBody

Probe connectivity from unsaved form values (no repo id required).

## Properties

Name | Type
------------ | -------------
`branch` | string
`project_ids` | Array&lt;string&gt;
`provider` | string
`remote_url` | string
`subpath` | string
`token` | string

## Example

```typescript
import type { TestAutomationRepoBody } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "branch": null,
  "project_ids": null,
  "provider": null,
  "remote_url": null,
  "subpath": null,
  "token": null,
} satisfies TestAutomationRepoBody

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as TestAutomationRepoBody
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


