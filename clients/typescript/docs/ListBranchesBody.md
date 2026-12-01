
# ListBranchesBody

List branches from unsaved form values.

## Properties

Name | Type
------------ | -------------
`project_ids` | Array&lt;string&gt;
`provider` | string
`remote_url` | string
`token` | string

## Example

```typescript
import type { ListBranchesBody } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "project_ids": null,
  "provider": null,
  "remote_url": null,
  "token": null,
} satisfies ListBranchesBody

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ListBranchesBody
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


